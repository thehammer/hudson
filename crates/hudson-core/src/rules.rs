//! The rules a host sets on a surface's layout, and the changes checked
//! against them.
//!
//! A host owns the surfaces; agents and the host itself change their layouts.
//! [`Rules`] says what must stay true of one surface whoever asks:
//!
//! * the **anchor** pane is always there, exactly once, and never behind a
//!   tab (it is where the person's hands are);
//! * pane ids are unique and every split and tabs node is well formed;
//! * **protected** panes (live things the layout must not lose) stay in the
//!   tree, and a layout an agent writes also keeps them visible;
//! * ids under the **reserved prefix** are minted by the host alone;
//! * the **pinned** pane, if there is one, stays on screen and out of tabs.
//!
//! Every function here is pure: it reads a tree and answers with a new tree
//! or the first rule the change would break. The host stores the result.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde_json::Value;

use crate::tree::{Position, Tree};

/// The first rule a change would break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The pane named (to split, or to act on) is not in the tree.
    UnknownPane,
    /// A pane with that id already exists.
    DuplicatePane,
    /// The position is not one of the four splits.
    InvalidPosition,
    /// The layout is not a well-formed tree: unparseable, the anchor missing,
    /// repeated or inside a tabs node, a repeated id, or a malformed node.
    InvalidLayout,
    /// The id starts with the reserved prefix and the host did not mint it.
    ReservedPaneId,
    /// The layout would drop a protected pane.
    ProtectedRemoved,
    /// The layout would put a protected pane behind another tab.
    ProtectedHidden,
    /// The layout would leave a protected pane less than the minimum share.
    ProtectedTooSmall,
    /// The layout would drop the pinned pane or put it inside a tabs node.
    PinnedRequired,
}

impl Error {
    /// A stable name for the rule, for a host or a binding that has to carry
    /// it across a wire. A host is free to show its own words instead.
    pub fn code(self) -> &'static str {
        match self {
            Error::UnknownPane => "unknown_pane",
            Error::DuplicatePane => "duplicate_pane",
            Error::InvalidPosition => "invalid_position",
            Error::InvalidLayout => "invalid_layout",
            Error::ReservedPaneId => "reserved_pane_id",
            Error::ProtectedRemoved => "protected_removed",
            Error::ProtectedHidden => "protected_hidden",
            Error::ProtectedTooSmall => "protected_too_small",
            Error::PinnedRequired => "pinned_required",
        }
    }
}

/// Who wrote a layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Author {
    /// The host's own placement. It keeps every protected pane, but may put a
    /// new tab in front of one.
    Host,
    /// An agent. Its layout must also leave every protected pane visible.
    Agent,
}

/// What must stay true of one surface's layout.
#[derive(Debug, Clone, Copy)]
pub struct Rules<'a> {
    /// The pane that is always present, exactly once, and never a tab.
    pub anchor: &'a str,
    /// Ids starting with this are the host's to mint; an agent cannot
    /// introduce one. `None`: no reserved ids.
    pub reserved_prefix: Option<&'a str>,
    /// Panes a layout must keep. `None` is the same as an empty set.
    pub protected: Option<&'a BTreeSet<String>>,
    /// The least share of the whole layout an agent's layout may leave a
    /// protected pane.
    pub min_protected_share: f32,
    /// A pane that must stay a leaf outside any tabs node. `None`: no such
    /// pane.
    pub pinned: Option<&'a str>,
}

impl<'a> Rules<'a> {
    /// Rules with an anchor and nothing else: no reserved ids, no protected
    /// or pinned panes.
    pub fn new(anchor: &'a str) -> Self {
        Rules {
            anchor,
            reserved_prefix: None,
            protected: None,
            min_protected_share: 0.0,
            pinned: None,
        }
    }

    /// Whether `pane_id` is under the reserved prefix.
    pub fn is_reserved(&self, pane_id: &str) -> bool {
        self.reserved_prefix
            .is_some_and(|prefix| pane_id.starts_with(prefix))
    }

    fn is_protected(&self, pane_id: &str) -> bool {
        self.protected.is_some_and(|p| p.contains(pane_id))
    }

    /// Check the structure of `tree`: exactly one anchor, unique ids, and
    /// every node well formed. A split has two or more children and one ratio
    /// per child. A tabs node has at least one child, one label per child, an
    /// `active` that names a child, and no anchor anywhere beneath it.
    pub fn validate(&self, tree: &Tree) -> Result<(), Error> {
        let ids = tree.pane_ids();
        if ids.iter().filter(|id| *id == self.anchor).count() != 1 {
            return Err(Error::InvalidLayout);
        }
        let mut seen = HashSet::new();
        for id in &ids {
            if !seen.insert(id) {
                return Err(Error::InvalidLayout);
            }
        }
        self.validate_node(tree)
    }

    fn validate_node(&self, node: &Tree) -> Result<(), Error> {
        match node {
            Tree::Leaf { .. } => Ok(()),
            Tree::Split {
                children, ratios, ..
            } => {
                if children.len() < 2 || children.len() != ratios.len() {
                    return Err(Error::InvalidLayout);
                }
                for child in children {
                    self.validate_node(child)?;
                }
                Ok(())
            }
            Tree::Tabs {
                children,
                labels,
                active,
                ..
            } => {
                if children.is_empty()
                    || labels.len() != children.len()
                    || *active >= children.len()
                {
                    return Err(Error::InvalidLayout);
                }
                if children.iter().any(|c| c.contains(self.anchor)) {
                    return Err(Error::InvalidLayout);
                }
                for child in children {
                    self.validate_node(child)?;
                }
                Ok(())
            }
        }
    }

    /// Re-declare the layout: answer with the tree that `payload` asks for,
    /// given the `current` one, or the first rule it would break. `current`
    /// is never changed.
    ///
    /// `payload` has one of two shapes:
    ///
    /// * a whole **tree** (an object with `"kind"`, bare or wrapped as
    ///   `{"tree": …}`), which replaces the layout after every rule is
    ///   checked; or
    /// * a flat **ratio map** `{"<pane_id>": <ratio>, …}`, which re-sizes the
    ///   splits whose direct children are all leaves named in the map and
    ///   leaves structure alone ([`Tree::apply_ratios`]).
    pub fn apply(&self, current: &Tree, payload: &Value, author: Author) -> Result<Tree, Error> {
        let tree_value = payload.get("tree").unwrap_or(payload);
        if tree_value.get("kind").is_some() {
            let new_tree: Tree =
                serde_json::from_value(tree_value.clone()).map_err(|_| Error::InvalidLayout)?;
            self.validate(&new_tree)?;
            self.ensure_no_reserved_ids(current, &new_tree)?;
            self.ensure_protected_kept(&new_tree)?;
            if author == Author::Agent {
                self.ensure_protected_visible(&new_tree)?;
            }
            if let Some(pinned) = self.pinned {
                if !new_tree.is_top_level_leaf(pinned) {
                    return Err(Error::PinnedRequired);
                }
            }
            return Ok(new_tree);
        }

        let map = payload.as_object().ok_or(Error::InvalidLayout)?;
        let ratios: HashMap<String, f32> = map
            .iter()
            .filter_map(|(k, v)| v.as_f64().map(|f| (k.clone(), f as f32)))
            .collect();
        if ratios.is_empty() {
            return Err(Error::InvalidLayout);
        }
        let mut result = current.clone();
        result.apply_ratios(&ratios);
        if author == Author::Agent {
            self.ensure_protected_visible(&result)?;
        }
        Ok(result)
    }

    /// `new_tree` must not introduce a reserved id: one that is not a
    /// protected pane and was not already in `current`.
    fn ensure_no_reserved_ids(&self, current: &Tree, new_tree: &Tree) -> Result<(), Error> {
        if self.reserved_prefix.is_none() {
            return Ok(());
        }
        let forged = new_tree
            .pane_ids()
            .iter()
            .any(|id| self.is_reserved(id) && !self.is_protected(id) && !current.contains(id));
        if forged {
            Err(Error::ReservedPaneId)
        } else {
            Ok(())
        }
    }

    /// `new_tree` must still contain every protected pane.
    fn ensure_protected_kept(&self, new_tree: &Tree) -> Result<(), Error> {
        let Some(protected) = self.protected else {
            return Ok(());
        };
        let kept: HashSet<String> = new_tree.pane_ids().into_iter().collect();
        if protected.iter().all(|pane| kept.contains(pane)) {
            Ok(())
        } else {
            Err(Error::ProtectedRemoved)
        }
    }

    /// `new_tree` must leave every protected pane visible: not behind another
    /// tab, and with at least `min_protected_share` of the whole layout.
    fn ensure_protected_visible(&self, new_tree: &Tree) -> Result<(), Error> {
        let Some(protected) = self.protected else {
            return Ok(());
        };
        let holds = |node: &Tree| node.pane_ids().iter().any(|id| protected.contains(id));
        if new_tree.hides(&holds) {
            return Err(Error::ProtectedHidden);
        }
        if new_tree.squeezes(self.min_protected_share, &holds) {
            return Err(Error::ProtectedTooSmall);
        }
        Ok(())
    }
}

impl Tree {
    /// Add the pane `pane_id` by splitting the leaf `relative_to` evenly, on
    /// the side `position` names. On an error the tree is unchanged.
    ///
    /// This checks the tree only. Whether the caller may use `pane_id` at all
    /// is the host's question: see [`Rules::is_reserved`].
    pub fn create_pane(
        &mut self,
        pane_id: &str,
        position: Position,
        relative_to: &str,
    ) -> Result<(), Error> {
        if self.contains(pane_id) {
            return Err(Error::DuplicatePane);
        }
        if !self.split_leaf(relative_to, position, pane_id) {
            return Err(Error::UnknownPane);
        }
        Ok(())
    }
}

/// The panes a change of layout removed and added, each in the order of the
/// tree it came from. Empty on both sides when the same panes are there.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PaneDiff {
    pub removed: Vec<String>,
    pub added: Vec<String>,
}

impl PaneDiff {
    /// The difference between the pane ids `before` and `after` a change.
    pub fn between(before: &[String], after: &[String]) -> Self {
        PaneDiff {
            removed: before
                .iter()
                .filter(|id| !after.contains(id))
                .cloned()
                .collect(),
            added: after
                .iter()
                .filter(|id| !before.contains(id))
                .cloned()
                .collect(),
        }
    }

    /// Whether the same panes are there before and after.
    pub fn is_empty(&self) -> bool {
        self.removed.is_empty() && self.added.is_empty()
    }
}

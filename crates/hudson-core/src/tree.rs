//! The pane tree: how one surface is divided.
//!
//! A [`Tree`] is a recursive description of a surface. Its leaves are panes,
//! each with an id that is unique on the surface; a [`Tree::Split`] lays its
//! children side by side or one above the other at given ratios; a
//! [`Tree::Tabs`] node stacks its children and shows one at a time.
//!
//! The tree holds structure only. What a pane shows travels separately, so a
//! content refresh never re-declares geometry.
//!
//! The serialised shape is a contract: hosts store it and renderers decode
//! it. `wire_shape_is_stable` in `tests/tree.rs` pins it.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// The direction a split lays its children out in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// Children left to right (a vertical divider between columns).
    Horizontal,
    /// Children top to bottom (a horizontal divider between rows).
    Vertical,
}

/// A node of a surface's layout.
///
/// The type alone does not make a tree valid: [`crate::Rules::validate`]
/// checks the invariants (unique ids, one anchor, well-formed nodes).
///
/// On the wire a node says its own kind:
/// `{"kind":"leaf","pane_id":"main"}`,
/// `{"kind":"split","direction":"horizontal","children":[…],"ratios":[0.5,0.5]}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Tree {
    /// A pane.
    Leaf { pane_id: String },
    /// Children side by side, with one ratio per child (by convention the
    /// ratios sum to about 1.0).
    Split {
        direction: Direction,
        children: Vec<Tree>,
        ratios: Vec<f32>,
    },
    /// Children stacked, one in front. Every tab is a real pane with its own
    /// id, so content reaches a hidden tab the same way it reaches a visible
    /// pane.
    Tabs {
        /// The tabs, in display order.
        children: Vec<Tree>,
        /// One display label per child.
        labels: Vec<String>,
        /// Index into `children` of the tab in front.
        active: usize,
        /// A name a host can find this node by when it places panes into
        /// regions. `None` means the node is nobody's named region. Left out
        /// of the serialised form when absent.
        #[serde(skip_serializing_if = "Option::is_none", default)]
        region: Option<String>,
    },
}

/// Where a new pane lands relative to the leaf it splits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    Left,
    Right,
    Above,
    Below,
}

impl Position {
    /// Parse the name an agent gives a position: `split_left`, `split_right`,
    /// `split_above` or `split_below`.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "split_left" => Some(Position::Left),
            "split_right" => Some(Position::Right),
            "split_above" => Some(Position::Above),
            "split_below" => Some(Position::Below),
            _ => None,
        }
    }

    /// The direction of the split this position makes.
    pub fn direction(self) -> Direction {
        match self {
            Position::Left | Position::Right => Direction::Horizontal,
            Position::Above | Position::Below => Direction::Vertical,
        }
    }

    /// Whether the new pane comes before the existing leaf in child order.
    pub fn new_pane_first(self) -> bool {
        matches!(self, Position::Left | Position::Above)
    }
}

/// What removing a leaf below a node found.
enum LeafRemoval {
    NotFound,
    Removed,
    /// The node itself is the leaf: its parent must drop it.
    IsLeaf,
}

/// What closing a tab below a node found.
enum TabRemoval {
    NotFound,
    Removed,
    /// The pane was the last tab of its tabs node: the parent removes the node.
    NodeEmptied,
}

impl Tree {
    /// A single pane.
    pub fn leaf(pane_id: impl Into<String>) -> Self {
        Tree::Leaf {
            pane_id: pane_id.into(),
        }
    }

    /// Every pane id, left to right, depth first.
    pub fn pane_ids(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.collect_pane_ids(&mut out);
        out
    }

    fn collect_pane_ids(&self, out: &mut Vec<String>) {
        match self {
            Tree::Leaf { pane_id } => out.push(pane_id.clone()),
            Tree::Split { children, .. } | Tree::Tabs { children, .. } => {
                for c in children {
                    c.collect_pane_ids(out);
                }
            }
        }
    }

    /// Whether the tree has a pane with this id.
    pub fn contains(&self, pane_id: &str) -> bool {
        match self {
            Tree::Leaf { pane_id: id } => id == pane_id,
            Tree::Split { children, .. } | Tree::Tabs { children, .. } => {
                children.iter().any(|c| c.contains(pane_id))
            }
        }
    }

    /// Whether `pane_id` is a leaf reached from the root through splits only:
    /// not inside a tabs node, so it is on screen and not behind another tab.
    pub fn is_top_level_leaf(&self, pane_id: &str) -> bool {
        match self {
            Tree::Leaf { pane_id: id } => id == pane_id,
            Tree::Split { children, .. } => children.iter().any(|c| c.is_top_level_leaf(pane_id)),
            Tree::Tabs { .. } => false,
        }
    }

    /// Replace the leaf `relative_to` with an even two-way split of that leaf
    /// and a new leaf `pane_id`, on the side `position` names. Returns whether
    /// the leaf was found. Does not check that `pane_id` is new: see
    /// [`Tree::create_pane`].
    pub fn split_leaf(&mut self, relative_to: &str, position: Position, pane_id: &str) -> bool {
        self.insert_beside(relative_to, position, &[0.5, 0.5], Tree::leaf(pane_id))
    }

    /// Replace the leaf `relative_to` with a split of that leaf and `node`,
    /// with `node` on the side `position` names and `ratios` in child order.
    /// Returns whether the leaf was found; the tree is unchanged when it was
    /// not.
    pub fn insert_beside(
        &mut self,
        relative_to: &str,
        position: Position,
        ratios: &[f32],
        node: Tree,
    ) -> bool {
        match self {
            Tree::Leaf { pane_id } => {
                if pane_id != relative_to {
                    return false;
                }
                let original = Tree::leaf(pane_id.clone());
                let children = if position.new_pane_first() {
                    vec![node, original]
                } else {
                    vec![original, node]
                };
                *self = Tree::Split {
                    direction: position.direction(),
                    children,
                    ratios: ratios.to_vec(),
                };
                true
            }
            Tree::Split { children, .. } | Tree::Tabs { children, .. } => {
                for child in children.iter_mut() {
                    if child.insert_beside(relative_to, position, ratios, node.clone()) {
                        return true;
                    }
                }
                false
            }
        }
    }

    // ── regions ──────────────────────────────────────────────────────────────

    /// A tabs node that is the region `region`, from an ordered
    /// `(pane_id, label)` list. `active` is clamped to the last tab.
    pub fn region_tabs(region: &str, tabs: &[(String, String)], active: usize) -> Self {
        Tree::Tabs {
            children: tabs
                .iter()
                .map(|(pane_id, _)| Tree::leaf(pane_id.clone()))
                .collect(),
            labels: tabs.iter().map(|(_, label)| label.clone()).collect(),
            active: active.min(tabs.len().saturating_sub(1)),
            region: Some(region.to_string()),
        }
    }

    /// The tabs node that is the region `region`, if the tree has one.
    pub fn region(&self, region: &str) -> Option<&Tree> {
        match self {
            Tree::Tabs {
                region: Some(name), ..
            } if name == region => Some(self),
            Tree::Split { children, .. } | Tree::Tabs { children, .. } => {
                children.iter().find_map(|c| c.region(region))
            }
            Tree::Leaf { .. } => None,
        }
    }

    /// Replace the region `region`'s tabs node with `replacement`. Returns
    /// false, and changes nothing, when the tree has no such region.
    pub fn replace_region(&mut self, region: &str, replacement: Tree) -> bool {
        if matches!(self, Tree::Tabs { region: Some(name), .. } if name == region) {
            *self = replacement;
            return true;
        }
        match self {
            Tree::Split { children, .. } | Tree::Tabs { children, .. } => {
                for child in children.iter_mut() {
                    if child.replace_region(region, replacement.clone()) {
                        return true;
                    }
                }
                false
            }
            Tree::Leaf { .. } => false,
        }
    }

    /// Remove the region `region`'s tabs node. The split that held it loses
    /// that child (its ratios renormalised), and a split or tabs node left
    /// with one child becomes that child. Returns false when the tree has no
    /// such region, and when the region is the whole tree (nothing would be
    /// left).
    pub fn remove_region(&mut self, region: &str) -> bool {
        self.remove_where(
            &|node| matches!(node, Tree::Tabs { region: Some(name), .. } if name == region),
        )
    }

    /// Remove the first node below the root that satisfies `pred`. Its parent
    /// split's ratios are renormalised, and a split or tabs node left with
    /// one child becomes that child. Returns whether a node was removed; the
    /// root itself never is.
    pub fn remove_where(&mut self, pred: &dyn Fn(&Tree) -> bool) -> bool {
        let (children, ratios) = match self {
            Tree::Split {
                children, ratios, ..
            } => (children, Some(ratios)),
            Tree::Tabs { children, .. } => (children, None),
            Tree::Leaf { .. } => return false,
        };

        if let Some(index) = children.iter().position(pred) {
            children.remove(index);
            if let Some(ratios) = ratios {
                if index < ratios.len() {
                    ratios.remove(index);
                }
                let sum: f32 = ratios.iter().sum();
                if sum > 0.0 {
                    ratios.iter_mut().for_each(|r| *r /= sum);
                }
            }
            self.collapse_single_child();
            return true;
        }

        let removed = children.iter_mut().any(|child| child.remove_where(pred));
        if removed {
            self.collapse_single_child();
        }
        removed
    }

    /// A split or tabs node left holding exactly one child becomes that child.
    fn collapse_single_child(&mut self) {
        let only = match self {
            Tree::Split { children, .. } | Tree::Tabs { children, .. } if children.len() == 1 => {
                Some(children.remove(0))
            }
            _ => None,
        };
        if let Some(child) = only {
            *self = child;
        }
    }

    /// Remove the leaf `pane_id` wherever it is. A split left with one child
    /// becomes that child (the remaining ratios are renormalised); a tabs node
    /// loses the tab, or goes entirely when it was its last. Returns whether a
    /// leaf was removed: `false` when there is no such leaf, and when the leaf
    /// is the whole tree (nothing would be left).
    pub fn remove_leaf(&mut self, pane_id: &str) -> bool {
        matches!(self.remove_leaf_inner(pane_id), LeafRemoval::Removed)
    }

    fn remove_leaf_inner(&mut self, pane_id: &str) -> LeafRemoval {
        match self {
            Tree::Leaf { pane_id: id } => {
                if id == pane_id {
                    LeafRemoval::IsLeaf
                } else {
                    LeafRemoval::NotFound
                }
            }
            Tree::Split {
                children, ratios, ..
            } => {
                for i in 0..children.len() {
                    match children[i].remove_leaf_inner(pane_id) {
                        LeafRemoval::NotFound => continue,
                        LeafRemoval::Removed => return LeafRemoval::Removed,
                        LeafRemoval::IsLeaf => {
                            children.remove(i);
                            if i < ratios.len() {
                                ratios.remove(i);
                            }
                            let sum: f32 = ratios.iter().sum();
                            if sum > 0.0 {
                                ratios.iter_mut().for_each(|r| *r /= sum);
                            }
                            if children.len() == 1 {
                                *self = children.remove(0);
                            }
                            return LeafRemoval::Removed;
                        }
                    }
                }
                LeafRemoval::NotFound
            }
            Tree::Tabs {
                children,
                labels,
                active,
                ..
            } => {
                for i in 0..children.len() {
                    match children[i].remove_leaf_inner(pane_id) {
                        LeafRemoval::NotFound => continue,
                        LeafRemoval::Removed => return LeafRemoval::Removed,
                        // Its last tab: the whole tabs node goes, as in `remove_tab`.
                        LeafRemoval::IsLeaf if children.len() == 1 => return LeafRemoval::IsLeaf,
                        LeafRemoval::IsLeaf => {
                            children.remove(i);
                            if i < labels.len() {
                                labels.remove(i);
                            }
                            if i < *active || *active >= children.len() {
                                *active = active.saturating_sub(1);
                            }
                            return LeafRemoval::Removed;
                        }
                    }
                }
                LeafRemoval::NotFound
            }
        }
    }

    /// Close the tab `pane_id`: remove it from the tabs node that holds it.
    /// Returns `false`, and changes nothing, when `pane_id` is not a tab (a
    /// plain leaf, or an unknown id), or when it is the only tab of a tabs
    /// node that is the whole tree.
    ///
    /// The node stays valid. `labels` stay parallel to `children`. `active`
    /// keeps pointing at the same tab when a tab before it closes, moves to
    /// the tab that slides into place (the next one, else the previous) when
    /// the active tab closes, and is untouched when a later tab closes.
    /// Closing a tabs node's last tab removes the node, and a split left with
    /// one child becomes that child, with the remaining ratios renormalised.
    pub fn remove_tab(&mut self, pane_id: &str) -> bool {
        matches!(self.remove_tab_inner(pane_id), TabRemoval::Removed)
    }

    fn remove_tab_inner(&mut self, pane_id: &str) -> TabRemoval {
        match self {
            Tree::Tabs {
                children,
                labels,
                active,
                ..
            } => {
                let Some(index) = children
                    .iter()
                    .position(|c| matches!(c, Tree::Leaf { pane_id: p } if p == pane_id))
                else {
                    return TabRemoval::NotFound;
                };
                if children.len() == 1 {
                    return TabRemoval::NodeEmptied;
                }
                children.remove(index);
                if index < labels.len() {
                    labels.remove(index);
                }
                if index < *active {
                    *active -= 1;
                } else if index == *active {
                    *active = (*active).min(children.len() - 1);
                }
                TabRemoval::Removed
            }
            Tree::Split {
                children, ratios, ..
            } => {
                for i in 0..children.len() {
                    match children[i].remove_tab_inner(pane_id) {
                        TabRemoval::NotFound => continue,
                        TabRemoval::Removed => return TabRemoval::Removed,
                        TabRemoval::NodeEmptied => {
                            children.remove(i);
                            if i < ratios.len() {
                                ratios.remove(i);
                            }
                            let sum: f32 = ratios.iter().sum();
                            if sum > 0.0 {
                                ratios.iter_mut().for_each(|r| *r /= sum);
                            }
                            if children.len() == 1 {
                                let only = children.remove(0);
                                *self = only;
                            }
                            return TabRemoval::Removed;
                        }
                    }
                }
                TabRemoval::NotFound
            }
            Tree::Leaf { .. } => TabRemoval::NotFound,
        }
    }

    /// Apply a flat `pane_id -> ratio` map: every split whose direct children
    /// are all leaves named in the map takes those ratios, normalised to sum
    /// to 1.0. Structure is untouched. A tabs node has no ratios of its own;
    /// its children are still visited.
    pub fn apply_ratios(&mut self, ratios: &HashMap<String, f32>) {
        match self {
            Tree::Split {
                children,
                ratios: r,
                ..
            } => {
                let direct: Option<Vec<f32>> = children
                    .iter()
                    .map(|c| match c {
                        Tree::Leaf { pane_id } => ratios.get(pane_id).copied(),
                        _ => None,
                    })
                    .collect();
                if let Some(values) = direct {
                    let sum: f32 = values.iter().sum();
                    if sum > 0.0 {
                        *r = values.iter().map(|v| v / sum).collect();
                    }
                }
                for child in children.iter_mut() {
                    child.apply_ratios(ratios);
                }
            }
            Tree::Tabs { children, .. } => {
                for child in children.iter_mut() {
                    child.apply_ratios(ratios);
                }
            }
            Tree::Leaf { .. } => {}
        }
    }

    /// Whether some node for which `holds` is true sits behind another tab: a
    /// child of a tabs node that is not the one in front.
    pub fn hides(&self, holds: &dyn Fn(&Tree) -> bool) -> bool {
        match self {
            Tree::Leaf { .. } => false,
            Tree::Split { children, .. } => children.iter().any(|c| c.hides(holds)),
            Tree::Tabs {
                children, active, ..
            } => children
                .iter()
                .enumerate()
                .any(|(i, c)| (i != *active && holds(c)) || c.hides(holds)),
        }
    }

    /// Whether some node for which `holds` is true gets less than `min_share`
    /// of the whole layout. A node's share is the product of the normalised
    /// ratios on the way down to it (two 0.3 splits leave 0.09); every tab of
    /// a tabs node has the node's whole share. A split that holds such a node
    /// and carries a zero, negative or non-finite ratio counts as squeezing it.
    pub fn squeezes(&self, min_share: f32, holds: &dyn Fn(&Tree) -> bool) -> bool {
        self.squeezes_at(1.0, min_share, holds)
    }

    fn squeezes_at(&self, share: f32, min_share: f32, holds: &dyn Fn(&Tree) -> bool) -> bool {
        match self {
            Tree::Leaf { .. } => false,
            Tree::Split {
                children, ratios, ..
            } => {
                if holds(self) && ratios.iter().any(|r| !r.is_finite() || *r <= 0.0) {
                    return true;
                }
                let total: f32 = ratios.iter().sum();
                children.iter().zip(ratios).any(|(child, ratio)| {
                    let child_share = share * ratio / total;
                    (holds(child) && child_share < min_share)
                        || child.squeezes_at(child_share, min_share, holds)
                })
            }
            Tree::Tabs { children, .. } => children
                .iter()
                .any(|c| c.squeezes_at(share, min_share, holds)),
        }
    }
}

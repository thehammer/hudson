//! Layouts written by hand: a friendlier form of the tree.
//!
//! The [`Tree`] a host stores is exact but not pleasant to write. A
//! [`LayoutNode`] is the same structure as a person or an agent would write
//! it in a data file: no `kind` tags, tabs listed as `(pane, label)` pairs,
//! and the tab in front named by its pane and not by its position, so
//! reordering the tabs cannot silently change which one is shown.
//!
//! ```yaml
//! direction: vertical
//! ratios: [0.6, 0.4]
//! children:
//!   - region: detail
//!     active: board
//!     tabs:
//!       - { pane: board, label: Board }
//!   - pane: main
//! ```
//!
//! [`LayoutNode::to_tree`] turns it into a [`Tree`]. That conversion checks
//! nothing: the host checks the result against its [`crate::Rules`], as it
//! does every other layout. A host that keeps named layouts wraps this node
//! with whatever else its layouts carry, such as what feeds each pane.

use serde::Deserialize;

use crate::tree::{Direction, Tree};

/// One tab of a [`LayoutNode::Tabs`]: a pane and its caption.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TabEntry {
    pub pane: String,
    pub label: String,
}

/// A node of a layout as written by hand.
///
/// The three shapes are told apart by their fields: `{ tabs, active }` is a
/// tabs node, `{ direction, ratios, children }` a split, `{ pane }` a leaf.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum LayoutNode {
    Tabs {
        tabs: Vec<TabEntry>,
        /// The pane id of the tab in front.
        active: String,
        /// The region this node is, if it is one.
        #[serde(default)]
        region: Option<String>,
    },
    Split {
        direction: Direction,
        ratios: Vec<f32>,
        children: Vec<LayoutNode>,
    },
    Leaf {
        pane: String,
    },
}

impl LayoutNode {
    /// The tree this node describes. Purely structural. An `active` that
    /// names none of the tabs puts the first tab in front.
    pub fn to_tree(&self) -> Tree {
        match self {
            LayoutNode::Leaf { pane } => Tree::leaf(pane.clone()),
            LayoutNode::Split {
                direction,
                ratios,
                children,
            } => Tree::Split {
                direction: *direction,
                children: children.iter().map(LayoutNode::to_tree).collect(),
                ratios: ratios.clone(),
            },
            LayoutNode::Tabs {
                tabs,
                active,
                region,
            } => Tree::Tabs {
                children: tabs.iter().map(|t| Tree::leaf(t.pane.clone())).collect(),
                labels: tabs.iter().map(|t| t.label.clone()).collect(),
                active: tabs.iter().position(|t| &t.pane == active).unwrap_or(0),
                region: region.clone(),
            },
        }
    }

    /// Whether `pane` is listed as a tab anywhere in this layout. A host uses
    /// it to refuse a layout that would put its anchor behind a tab, with an
    /// error of its own, before the tree is ever built.
    pub fn has_tab(&self, pane: &str) -> bool {
        match self {
            LayoutNode::Leaf { .. } => false,
            LayoutNode::Split { children, .. } => children.iter().any(|c| c.has_tab(pane)),
            LayoutNode::Tabs { tabs, .. } => tabs.iter().any(|t| t.pane == pane),
        }
    }
}

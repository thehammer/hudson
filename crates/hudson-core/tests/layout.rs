//! Layouts written by hand, through the public API.

use hudson_core::layout::{LayoutNode, TabEntry};
use hudson_core::{Direction, Rules, Tree};
use serde_json::json;

fn parse(value: serde_json::Value) -> LayoutNode {
    serde_json::from_value(value).expect("a layout")
}

#[test]
fn the_three_shapes_are_told_apart_by_their_fields() {
    assert_eq!(
        parse(json!({ "pane": "main" })),
        LayoutNode::Leaf {
            pane: "main".into()
        }
    );
    assert!(matches!(
        parse(json!({ "direction": "horizontal", "ratios": [0.5, 0.5],
                      "children": [{ "pane": "a" }, { "pane": "b" }] })),
        LayoutNode::Split {
            direction: Direction::Horizontal,
            ..
        }
    ));
    assert_eq!(
        parse(json!({ "active": "a", "tabs": [{ "pane": "a", "label": "A" }] })),
        LayoutNode::Tabs {
            tabs: vec![TabEntry {
                pane: "a".into(),
                label: "A".into()
            }],
            active: "a".into(),
            region: None,
        }
    );
}

#[test]
fn a_hand_written_layout_becomes_the_tree_it_describes() {
    let layout = parse(json!({
        "direction": "vertical",
        "ratios": [0.6, 0.4],
        "children": [
            { "region": "detail", "active": "b",
              "tabs": [{ "pane": "a", "label": "A" }, { "pane": "b", "label": "B" }] },
            { "pane": "main" }
        ]
    }));
    let tree = layout.to_tree();
    assert_eq!(
        tree,
        Tree::Split {
            direction: Direction::Vertical,
            children: vec![
                Tree::Tabs {
                    children: vec![Tree::leaf("a"), Tree::leaf("b")],
                    labels: vec!["A".into(), "B".into()],
                    active: 1,
                    region: Some("detail".into()),
                },
                Tree::leaf("main"),
            ],
            ratios: vec![0.6, 0.4],
        }
    );
    assert_eq!(Rules::new("main").validate(&tree), Ok(()));
}

#[test]
fn the_tab_in_front_is_named_by_its_pane_so_reordering_keeps_it() {
    let one = parse(json!({ "active": "b",
        "tabs": [{ "pane": "a", "label": "A" }, { "pane": "b", "label": "B" }] }));
    let other = parse(json!({ "active": "b",
        "tabs": [{ "pane": "b", "label": "B" }, { "pane": "a", "label": "A" }] }));
    assert!(matches!(one.to_tree(), Tree::Tabs { active: 1, .. }));
    assert!(matches!(other.to_tree(), Tree::Tabs { active: 0, .. }));
}

#[test]
fn an_active_that_names_no_tab_puts_the_first_in_front() {
    let layout = parse(json!({ "active": "gone", "tabs": [{ "pane": "a", "label": "A" }] }));
    assert!(matches!(layout.to_tree(), Tree::Tabs { active: 0, .. }));
}

#[test]
fn converting_checks_nothing_and_the_rules_catch_a_bad_layout() {
    // One child in a split: the node converts, the rules refuse it.
    let layout = parse(json!({ "direction": "vertical", "ratios": [1.0],
                               "children": [{ "pane": "main" }] }));
    assert!(Rules::new("main").validate(&layout.to_tree()).is_err());
}

#[test]
fn a_pane_listed_as_a_tab_is_found_at_any_depth() {
    let layout = parse(json!({
        "direction": "vertical",
        "ratios": [0.5, 0.5],
        "children": [
            { "active": "main", "tabs": [{ "pane": "main", "label": "Main" }] },
            { "pane": "side" }
        ]
    }));
    assert!(layout.has_tab("main"));
    assert!(!layout.has_tab("side"));
    assert!(!layout.has_tab("missing"));
}

//! The pane tree and its mutations, through the public API.

use std::collections::HashMap;

use hudson_core::{Direction, Position, Tree};
use serde_json::json;

fn split(direction: Direction, children: Vec<Tree>, ratios: Vec<f32>) -> Tree {
    Tree::Split {
        direction,
        children,
        ratios,
    }
}

fn tabs(ids: &[&str], active: usize) -> Tree {
    Tree::Tabs {
        children: ids.iter().map(|id| Tree::leaf(*id)).collect(),
        labels: ids.iter().map(|id| id.to_string()).collect(),
        active,
        region: None,
    }
}

fn ids(tree: &Tree) -> Vec<String> {
    tree.pane_ids()
}

// ── the stored shape ─────────────────────────────────────────────────────────

#[test]
fn wire_shape_is_stable() {
    let tree = split(
        Direction::Horizontal,
        vec![
            Tree::leaf("main"),
            Tree::Tabs {
                children: vec![Tree::leaf("a"), Tree::leaf("b")],
                labels: vec!["A".into(), "B".into()],
                active: 1,
                region: Some("detail".into()),
            },
        ],
        vec![0.5, 0.5],
    );
    let expected = json!({
        "kind": "split",
        "direction": "horizontal",
        "children": [
            { "kind": "leaf", "pane_id": "main" },
            {
                "kind": "tabs",
                "children": [
                    { "kind": "leaf", "pane_id": "a" },
                    { "kind": "leaf", "pane_id": "b" }
                ],
                "labels": ["A", "B"],
                "active": 1,
                "region": "detail"
            }
        ],
        "ratios": [0.5, 0.5]
    });
    assert_eq!(serde_json::to_value(&tree).unwrap(), expected);
    assert_eq!(serde_json::from_value::<Tree>(expected).unwrap(), tree);
}

#[test]
fn a_tabs_node_with_no_region_leaves_the_key_out() {
    let value = serde_json::to_value(tabs(&["a"], 0)).unwrap();
    assert!(value.get("region").is_none());
    let back: Tree =
        serde_json::from_value(json!({"kind":"tabs","children":[],"labels":[],"active":0}))
            .unwrap();
    assert!(matches!(back, Tree::Tabs { region: None, .. }));
}

#[test]
fn a_vertical_split_is_spelled_vertical() {
    let value = serde_json::to_value(Direction::Vertical).unwrap();
    assert_eq!(value, json!("vertical"));
}

// ── reading ──────────────────────────────────────────────────────────────────

#[test]
fn pane_ids_come_left_to_right_depth_first() {
    let tree = split(
        Direction::Vertical,
        vec![
            tabs(&["a", "b"], 0),
            split(
                Direction::Horizontal,
                vec![Tree::leaf("c"), Tree::leaf("d")],
                vec![0.5, 0.5],
            ),
        ],
        vec![0.5, 0.5],
    );
    assert_eq!(ids(&tree), ["a", "b", "c", "d"]);
    assert!(tree.contains("d"));
    assert!(!tree.contains("e"));
}

#[test]
fn a_leaf_inside_tabs_is_not_top_level() {
    let tree = split(
        Direction::Vertical,
        vec![tabs(&["a"], 0), Tree::leaf("main")],
        vec![0.5, 0.5],
    );
    assert!(tree.is_top_level_leaf("main"));
    assert!(!tree.is_top_level_leaf("a"));
    assert!(!tree.is_top_level_leaf("missing"));
}

// ── positions ────────────────────────────────────────────────────────────────

#[test]
fn a_position_is_one_of_four_names() {
    assert_eq!(Position::parse("split_left"), Some(Position::Left));
    assert_eq!(Position::parse("split_right"), Some(Position::Right));
    assert_eq!(Position::parse("split_above"), Some(Position::Above));
    assert_eq!(Position::parse("split_below"), Some(Position::Below));
    assert_eq!(Position::parse("left"), None);
}

// ── creating panes ───────────────────────────────────────────────────────────

#[test]
fn a_new_pane_splits_its_neighbour_evenly_on_the_side_asked() {
    let mut tree = Tree::leaf("main");
    tree.create_pane("side", Position::Right, "main").unwrap();
    assert_eq!(
        tree,
        split(
            Direction::Horizontal,
            vec![Tree::leaf("main"), Tree::leaf("side")],
            vec![0.5, 0.5]
        )
    );

    let mut tree = Tree::leaf("main");
    tree.create_pane("top", Position::Above, "main").unwrap();
    assert_eq!(
        tree,
        split(
            Direction::Vertical,
            vec![Tree::leaf("top"), Tree::leaf("main")],
            vec![0.5, 0.5]
        )
    );
}

#[test]
fn a_pane_id_cannot_be_used_twice() {
    let mut tree = Tree::leaf("main");
    tree.create_pane("side", Position::Right, "main").unwrap();
    let before = tree.clone();
    assert_eq!(
        tree.create_pane("side", Position::Left, "main"),
        Err(hudson_core::Error::DuplicatePane)
    );
    assert_eq!(tree, before);
}

#[test]
fn a_pane_cannot_be_placed_beside_one_that_is_not_there() {
    let mut tree = Tree::leaf("main");
    assert_eq!(
        tree.create_pane("side", Position::Right, "nowhere"),
        Err(hudson_core::Error::UnknownPane)
    );
    assert_eq!(tree, Tree::leaf("main"));
}

#[test]
fn the_same_calls_build_the_same_tree() {
    let build = || {
        let mut tree = Tree::leaf("main");
        tree.create_pane("a", Position::Right, "main").unwrap();
        tree.create_pane("b", Position::Below, "a").unwrap();
        tree.create_pane("c", Position::Left, "main").unwrap();
        serde_json::to_vec(&tree).unwrap()
    };
    assert_eq!(build(), build());
}

// ── removing leaves ──────────────────────────────────────────────────────────

#[test]
fn a_split_left_with_one_child_becomes_that_child() {
    let mut tree = split(
        Direction::Horizontal,
        vec![Tree::leaf("main"), Tree::leaf("side")],
        vec![0.7, 0.3],
    );
    assert!(tree.remove_leaf("side"));
    assert_eq!(tree, Tree::leaf("main"));
}

#[test]
fn removing_a_leaf_renormalises_the_ratios_that_remain() {
    let mut tree = split(
        Direction::Horizontal,
        vec![Tree::leaf("a"), Tree::leaf("b"), Tree::leaf("c")],
        vec![0.5, 0.25, 0.25],
    );
    assert!(tree.remove_leaf("a"));
    assert_eq!(
        tree,
        split(
            Direction::Horizontal,
            vec![Tree::leaf("b"), Tree::leaf("c")],
            vec![0.5, 0.5]
        )
    );
}

#[test]
fn the_whole_tree_cannot_be_removed() {
    let mut tree = Tree::leaf("main");
    assert!(!tree.remove_leaf("main"));
    assert!(!tree.remove_leaf("missing"));
    assert_eq!(tree, Tree::leaf("main"));
}

#[test]
fn removing_the_last_tab_as_a_leaf_removes_the_tabs_node() {
    let mut tree = split(
        Direction::Vertical,
        vec![tabs(&["a"], 0), Tree::leaf("main")],
        vec![0.5, 0.5],
    );
    assert!(tree.remove_leaf("a"));
    assert_eq!(tree, Tree::leaf("main"));
}

#[test]
fn removing_a_tab_as_a_leaf_keeps_active_on_a_real_tab() {
    let mut tree = tabs(&["a", "b", "c"], 2);
    assert!(tree.remove_leaf("a"));
    assert_eq!(tree, tabs(&["b", "c"], 1));
    let mut tree = tabs(&["a", "b", "c"], 2);
    assert!(tree.remove_leaf("c"));
    assert_eq!(tree, tabs(&["a", "b"], 1));
}

// ── closing tabs ─────────────────────────────────────────────────────────────

#[test]
fn closing_a_tab_before_the_active_one_keeps_the_same_tab_in_front() {
    let mut tree = tabs(&["a", "b", "c"], 2);
    assert!(tree.remove_tab("a"));
    assert_eq!(tree, tabs(&["b", "c"], 1));
}

#[test]
fn closing_the_active_tab_brings_the_next_one_forward_or_else_the_previous() {
    let mut tree = tabs(&["a", "b", "c"], 1);
    assert!(tree.remove_tab("b"));
    assert_eq!(tree, tabs(&["a", "c"], 1));
    let mut tree = tabs(&["a", "b"], 1);
    assert!(tree.remove_tab("b"));
    assert_eq!(tree, tabs(&["a"], 0));
}

#[test]
fn closing_a_later_tab_leaves_active_alone() {
    let mut tree = tabs(&["a", "b", "c"], 0);
    assert!(tree.remove_tab("c"));
    assert_eq!(tree, tabs(&["a", "b"], 0));
}

#[test]
fn closing_the_last_tab_removes_the_node_and_collapses_the_split() {
    let mut tree = split(
        Direction::Vertical,
        vec![tabs(&["a"], 0), Tree::leaf("main")],
        vec![0.6, 0.4],
    );
    assert!(tree.remove_tab("a"));
    assert_eq!(tree, Tree::leaf("main"));
}

#[test]
fn only_a_tab_can_be_closed() {
    let mut tree = split(
        Direction::Vertical,
        vec![tabs(&["a", "b"], 0), Tree::leaf("main")],
        vec![0.5, 0.5],
    );
    let before = tree.clone();
    assert!(!tree.remove_tab("main"));
    assert!(!tree.remove_tab("missing"));
    assert_eq!(tree, before);
}

#[test]
fn the_only_tab_of_a_tree_that_is_all_tabs_cannot_be_closed() {
    let mut tree = tabs(&["a"], 0);
    assert!(!tree.remove_tab("a"));
    assert_eq!(tree, tabs(&["a"], 0));
}

// ── ratios ───────────────────────────────────────────────────────────────────

#[test]
fn a_ratio_map_resizes_a_split_of_named_leaves_and_normalises() {
    let mut tree = split(
        Direction::Horizontal,
        vec![Tree::leaf("a"), Tree::leaf("b")],
        vec![0.5, 0.5],
    );
    tree.apply_ratios(&HashMap::from([
        ("a".to_string(), 3.0),
        ("b".to_string(), 1.0),
    ]));
    assert_eq!(
        tree,
        split(
            Direction::Horizontal,
            vec![Tree::leaf("a"), Tree::leaf("b")],
            vec![0.75, 0.25]
        )
    );
}

#[test]
fn a_ratio_map_that_misses_a_child_leaves_that_split_alone() {
    let mut tree = split(
        Direction::Horizontal,
        vec![Tree::leaf("a"), Tree::leaf("b")],
        vec![0.5, 0.5],
    );
    let before = tree.clone();
    tree.apply_ratios(&HashMap::from([("a".to_string(), 3.0)]));
    assert_eq!(tree, before);
}

#[test]
fn a_ratio_map_reaches_a_split_inside_a_tab() {
    let inner = split(
        Direction::Horizontal,
        vec![Tree::leaf("a"), Tree::leaf("b")],
        vec![0.5, 0.5],
    );
    let mut tree = Tree::Tabs {
        children: vec![inner],
        labels: vec!["t".into()],
        active: 0,
        region: None,
    };
    tree.apply_ratios(&HashMap::from([
        ("a".to_string(), 1.0),
        ("b".to_string(), 3.0),
    ]));
    let Tree::Tabs { children, .. } = &tree else {
        panic!("still tabs");
    };
    assert_eq!(
        children[0],
        split(
            Direction::Horizontal,
            vec![Tree::leaf("a"), Tree::leaf("b")],
            vec![0.25, 0.75]
        )
    );
}

// ── visibility ───────────────────────────────────────────────────────────────

#[test]
fn a_pane_behind_another_tab_is_hidden() {
    let holds = |node: &Tree| node.contains("b");
    assert!(tabs(&["a", "b"], 0).hides(&holds));
    assert!(!tabs(&["a", "b"], 1).hides(&holds));
    let in_split = split(
        Direction::Vertical,
        vec![Tree::leaf("b"), tabs(&["a", "c"], 0)],
        vec![0.5, 0.5],
    );
    assert!(!in_split.hides(&holds));
}

#[test]
fn a_share_is_the_product_of_the_ratios_on_the_way_down() {
    let holds = |node: &Tree| node.contains("t");
    let nested = split(
        Direction::Horizontal,
        vec![
            Tree::leaf("main"),
            split(
                Direction::Vertical,
                vec![Tree::leaf("x"), Tree::leaf("t")],
                vec![0.7, 0.3],
            ),
        ],
        vec![0.7, 0.3],
    );
    // 0.3 of 0.3 is 0.09.
    assert!(nested.squeezes(0.1, &holds));
    assert!(!nested.squeezes(0.08, &holds));
}

#[test]
fn a_split_with_a_zero_ratio_squeezes_what_it_holds() {
    let holds = |node: &Tree| node.contains("t");
    let tree = split(
        Direction::Horizontal,
        vec![Tree::leaf("main"), Tree::leaf("t")],
        vec![0.0, 1.0],
    );
    assert!(tree.squeezes(0.1, &holds));
}

// ── regions ──────────────────────────────────────────────────────────────────

fn region(name: &str, ids: &[&str], active: usize) -> Tree {
    let tabs: Vec<(String, String)> = ids
        .iter()
        .map(|id| (id.to_string(), id.to_uppercase()))
        .collect();
    Tree::region_tabs(name, &tabs, active)
}

#[test]
fn a_region_is_a_tabs_node_that_carries_its_name() {
    let node = region("detail", &["a", "b"], 1);
    assert_eq!(
        node,
        Tree::Tabs {
            children: vec![Tree::leaf("a"), Tree::leaf("b")],
            labels: vec!["A".into(), "B".into()],
            active: 1,
            region: Some("detail".into()),
        }
    );
    // `active` cannot point past the last tab.
    assert!(matches!(
        region("detail", &["a"], 9),
        Tree::Tabs { active: 0, .. }
    ));
}

#[test]
fn a_region_is_found_by_name_wherever_it_is() {
    let tree = split(
        Direction::Vertical,
        vec![region("detail", &["a"], 0), Tree::leaf("main")],
        vec![0.6, 0.4],
    );
    assert_eq!(tree.region("detail"), Some(&region("detail", &["a"], 0)));
    assert_eq!(tree.region("other"), None);
    // A tabs node with no name is nobody's region.
    assert_eq!(tabs(&["a"], 0).region("detail"), None);
}

#[test]
fn a_node_goes_in_beside_a_leaf_at_the_ratios_given() {
    let mut tree = Tree::leaf("main");
    assert!(tree.insert_beside(
        "main",
        Position::Above,
        &[0.6, 0.4],
        region("detail", &["a"], 0)
    ));
    assert_eq!(
        tree,
        split(
            Direction::Vertical,
            vec![region("detail", &["a"], 0), Tree::leaf("main")],
            vec![0.6, 0.4],
        )
    );
    let before = tree.clone();
    assert!(!tree.insert_beside("nowhere", Position::Left, &[0.5, 0.5], Tree::leaf("x")));
    assert_eq!(tree, before);
}

#[test]
fn replacing_a_region_swaps_its_whole_tabs_node() {
    let mut tree = split(
        Direction::Vertical,
        vec![region("detail", &["a"], 0), Tree::leaf("main")],
        vec![0.6, 0.4],
    );
    assert!(tree.replace_region("detail", region("detail", &["a", "b"], 1)));
    assert_eq!(tree.pane_ids(), ["a", "b", "main"]);
    let before = tree.clone();
    assert!(!tree.replace_region("other", Tree::leaf("x")));
    assert_eq!(tree, before);
}

#[test]
fn removing_a_region_collapses_the_split_that_held_it() {
    let mut tree = split(
        Direction::Vertical,
        vec![region("detail", &["a", "b"], 0), Tree::leaf("main")],
        vec![0.6, 0.4],
    );
    assert!(tree.remove_region("detail"));
    assert_eq!(tree, Tree::leaf("main"));
    assert!(!tree.remove_region("detail"));
}

#[test]
fn removing_a_region_renormalises_the_ratios_of_a_split_that_stays() {
    let mut tree = split(
        Direction::Horizontal,
        vec![
            region("detail", &["a"], 0),
            Tree::leaf("main"),
            Tree::leaf("side"),
        ],
        vec![0.5, 0.25, 0.25],
    );
    assert!(tree.remove_region("detail"));
    assert_eq!(
        tree,
        split(
            Direction::Horizontal,
            vec![Tree::leaf("main"), Tree::leaf("side")],
            vec![0.5, 0.5],
        )
    );
}

#[test]
fn a_region_that_is_the_whole_tree_cannot_be_removed() {
    let mut tree = region("detail", &["a"], 0);
    assert!(!tree.remove_region("detail"));
    assert_eq!(tree, region("detail", &["a"], 0));
}

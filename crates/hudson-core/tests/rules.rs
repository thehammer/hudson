//! The rules of a surface and the checked changes of layout, through the
//! public API.

use std::collections::BTreeSet;

use hudson_core::{Author, Error, PaneDiff, Position, Rules, Tree};
use serde_json::{json, Value};

const ANCHOR: &str = "main";

fn rules() -> Rules<'static> {
    Rules::new(ANCHOR)
}

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

fn leaf(id: &str) -> Value {
    json!({ "kind": "leaf", "pane_id": id })
}

fn hsplit(children: Vec<Value>, ratios: Vec<f64>) -> Value {
    json!({ "kind": "split", "direction": "horizontal", "children": children, "ratios": ratios })
}

fn tabs(ids: &[&str], active: usize) -> Value {
    json!({
        "kind": "tabs",
        "children": ids.iter().map(|id| leaf(id)).collect::<Vec<_>>(),
        "labels": ids,
        "active": active,
    })
}

fn two_panes() -> Tree {
    let mut tree = Tree::leaf(ANCHOR);
    tree.create_pane("side", Position::Right, ANCHOR).unwrap();
    tree
}

// ── structure ────────────────────────────────────────────────────────────────

#[test]
fn a_whole_tree_replaces_the_layout_bare_or_wrapped() {
    let payload = hsplit(vec![leaf("a"), leaf(ANCHOR)], vec![0.3, 0.7]);
    let bare = rules()
        .apply(&Tree::leaf(ANCHOR), &payload, Author::Agent)
        .unwrap();
    let wrapped = rules()
        .apply(
            &Tree::leaf(ANCHOR),
            &json!({ "tree": payload }),
            Author::Agent,
        )
        .unwrap();
    assert_eq!(bare, wrapped);
    assert_eq!(bare.pane_ids(), ["a", ANCHOR]);
}

#[test]
fn a_layout_has_exactly_one_anchor() {
    let none = hsplit(vec![leaf("a"), leaf("b")], vec![0.5, 0.5]);
    let two = hsplit(vec![leaf(ANCHOR), leaf(ANCHOR)], vec![0.5, 0.5]);
    for payload in [none, two] {
        assert_eq!(
            rules().apply(&Tree::leaf(ANCHOR), &payload, Author::Host),
            Err(Error::InvalidLayout)
        );
    }
}

#[test]
fn a_layout_cannot_repeat_a_pane_id() {
    let payload = hsplit(
        vec![leaf(ANCHOR), leaf("a"), leaf("a")],
        vec![0.4, 0.3, 0.3],
    );
    assert_eq!(
        rules().apply(&Tree::leaf(ANCHOR), &payload, Author::Host),
        Err(Error::InvalidLayout)
    );
}

#[test]
fn a_split_needs_two_children_and_a_ratio_for_each() {
    let one_child = hsplit(vec![leaf(ANCHOR)], vec![1.0]);
    let short_ratios = hsplit(vec![leaf(ANCHOR), leaf("a")], vec![1.0]);
    for payload in [one_child, short_ratios] {
        assert_eq!(
            rules().apply(&Tree::leaf(ANCHOR), &payload, Author::Host),
            Err(Error::InvalidLayout)
        );
    }
}

#[test]
fn a_tabs_node_needs_a_label_for_each_tab_and_an_active_that_names_one() {
    let no_labels = json!({ "kind": "tabs", "children": [leaf("a")], "labels": [], "active": 0 });
    let active_out_of_range = tabs(&["a"], 1);
    let empty = json!({ "kind": "tabs", "children": [], "labels": [], "active": 0 });
    for node in [no_labels, active_out_of_range, empty] {
        let payload = hsplit(vec![leaf(ANCHOR), node], vec![0.5, 0.5]);
        assert_eq!(
            rules().apply(&Tree::leaf(ANCHOR), &payload, Author::Host),
            Err(Error::InvalidLayout)
        );
    }
}

#[test]
fn the_anchor_is_never_a_tab() {
    let payload = tabs(&[ANCHOR, "a"], 0);
    assert_eq!(
        rules().apply(&Tree::leaf(ANCHOR), &payload, Author::Host),
        Err(Error::InvalidLayout)
    );
}

#[test]
fn a_payload_that_is_not_a_layout_is_refused() {
    let unknown_kind = json!({ "kind": "grid" });
    let not_an_object = json!([1, 2]);
    let no_numbers = json!({ "side": "wide" });
    for payload in [unknown_kind, not_an_object, no_numbers, json!({})] {
        assert_eq!(
            rules().apply(&two_panes(), &payload, Author::Agent),
            Err(Error::InvalidLayout)
        );
    }
}

#[test]
fn a_refused_layout_leaves_the_current_tree_as_it_was() {
    let current = two_panes();
    let before = current.clone();
    let _ = rules().apply(&current, &json!({ "kind": "grid" }), Author::Agent);
    assert_eq!(current, before);
}

// ── ratio maps ───────────────────────────────────────────────────────────────

#[test]
fn a_ratio_map_resizes_without_changing_structure() {
    let tree = rules()
        .apply(
            &two_panes(),
            &json!({ "main": 3, "side": 1 }),
            Author::Agent,
        )
        .unwrap();
    assert_eq!(tree.pane_ids(), two_panes().pane_ids());
    let Tree::Split { ratios, .. } = tree else {
        panic!("still a split");
    };
    assert_eq!(ratios, [0.75, 0.25]);
}

// ── reserved ids ─────────────────────────────────────────────────────────────

#[test]
fn an_id_under_the_reserved_prefix_is_reserved() {
    let rules = Rules {
        reserved_prefix: Some("live-"),
        ..rules()
    };
    assert!(rules.is_reserved("live-1"));
    assert!(!rules.is_reserved("alive"));
    assert!(!Rules::new(ANCHOR).is_reserved("live-1"));
}

#[test]
fn a_layout_cannot_introduce_a_reserved_id() {
    let rules = Rules {
        reserved_prefix: Some("live-"),
        ..rules()
    };
    let payload = hsplit(vec![leaf(ANCHOR), leaf("live-1")], vec![0.5, 0.5]);
    assert_eq!(
        rules.apply(&Tree::leaf(ANCHOR), &payload, Author::Host),
        Err(Error::ReservedPaneId)
    );
}

#[test]
fn a_reserved_id_already_in_the_layout_or_protected_may_stay() {
    let payload = hsplit(vec![leaf(ANCHOR), leaf("live-1")], vec![0.5, 0.5]);
    let already_there: Tree = serde_json::from_value(payload.clone()).unwrap();
    let with_prefix = Rules {
        reserved_prefix: Some("live-"),
        ..rules()
    };
    assert!(with_prefix
        .apply(&already_there, &payload, Author::Agent)
        .is_ok());

    let protected = set(&["live-1"]);
    let with_protected = Rules {
        protected: Some(&protected),
        ..with_prefix
    };
    assert!(with_protected
        .apply(&already_there, &payload, Author::Agent)
        .is_ok());
}

// ── protected panes ──────────────────────────────────────────────────────────

#[test]
fn a_layout_keeps_every_protected_pane_whoever_writes_it() {
    let protected = set(&["side"]);
    let rules = Rules {
        protected: Some(&protected),
        ..rules()
    };
    for author in [Author::Host, Author::Agent] {
        assert_eq!(
            rules.apply(&two_panes(), &leaf(ANCHOR), author),
            Err(Error::ProtectedRemoved)
        );
    }
}

#[test]
fn an_agent_cannot_put_a_protected_pane_behind_another_tab_but_the_host_can() {
    let protected = set(&["side"]);
    let rules = Rules {
        protected: Some(&protected),
        ..rules()
    };
    let payload = hsplit(
        vec![leaf(ANCHOR), tabs(&["other", "side"], 0)],
        vec![0.5, 0.5],
    );
    assert_eq!(
        rules.apply(&two_panes(), &payload, Author::Agent),
        Err(Error::ProtectedHidden)
    );
    assert!(rules.apply(&two_panes(), &payload, Author::Host).is_ok());

    let in_front = hsplit(
        vec![leaf(ANCHOR), tabs(&["other", "side"], 1)],
        vec![0.5, 0.5],
    );
    assert!(rules.apply(&two_panes(), &in_front, Author::Agent).is_ok());
}

#[test]
fn an_agent_cannot_shrink_a_protected_pane_below_the_minimum_share() {
    let protected = set(&["side"]);
    let rules = Rules {
        protected: Some(&protected),
        min_protected_share: 0.1,
        ..rules()
    };
    let payload = hsplit(vec![leaf(ANCHOR), leaf("side")], vec![0.95, 0.05]);
    assert_eq!(
        rules.apply(&two_panes(), &payload, Author::Agent),
        Err(Error::ProtectedTooSmall)
    );
    assert!(rules.apply(&two_panes(), &payload, Author::Host).is_ok());
    assert_eq!(
        rules.apply(
            &two_panes(),
            &json!({ "main": 19, "side": 1 }),
            Author::Agent
        ),
        Err(Error::ProtectedTooSmall)
    );
}

// ── the pinned pane ──────────────────────────────────────────────────────────

#[test]
fn the_pinned_pane_stays_in_the_layout_and_out_of_tabs() {
    let rules = Rules {
        pinned: Some("board"),
        ..rules()
    };
    let current: Tree =
        serde_json::from_value(hsplit(vec![leaf("board"), leaf(ANCHOR)], vec![0.5, 0.5])).unwrap();

    let dropped = leaf(ANCHOR);
    let in_tabs = hsplit(vec![tabs(&["board", "x"], 0), leaf(ANCHOR)], vec![0.5, 0.5]);
    for payload in [dropped, in_tabs] {
        assert_eq!(
            rules.apply(&current, &payload, Author::Host),
            Err(Error::PinnedRequired)
        );
    }

    let resized = hsplit(vec![leaf("board"), leaf(ANCHOR)], vec![0.2, 0.8]);
    assert!(rules.apply(&current, &resized, Author::Agent).is_ok());
}

// ── what changed ─────────────────────────────────────────────────────────────

#[test]
fn a_change_reports_the_panes_it_removed_and_added() {
    let before = ["main".to_string(), "a".to_string()];
    let after = ["b".to_string(), "main".to_string()];
    let diff = PaneDiff::between(&before, &after);
    assert_eq!(diff.removed, ["a"]);
    assert_eq!(diff.added, ["b"]);
    assert!(!diff.is_empty());
    assert!(PaneDiff::between(&before, &before).is_empty());
}

// ── the README's example ─────────────────────────────────────────────────────

#[test]
fn the_readme_example_serialises_as_shown() {
    let mut tree = Tree::leaf("main");
    tree.create_pane("diff", Position::Right, "main").unwrap();
    let tree = Rules::new("main")
        .apply(&tree, &json!({ "main": 2, "diff": 1 }), Author::Agent)
        .unwrap();
    assert_eq!(
        serde_json::to_string(&tree).unwrap(),
        concat!(
            r#"{"kind":"split","direction":"horizontal","children":["#,
            r#"{"kind":"leaf","pane_id":"main"},{"kind":"leaf","pane_id":"diff"}],"#,
            r#""ratios":[0.6666667,0.33333334]}"#
        )
    );
}

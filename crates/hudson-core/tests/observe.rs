//! What renderers report, and how it compares with the tree, through the
//! public API.

use hudson_core::observe::{compare, Reports};

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

// ── comparing one shape ──────────────────────────────────────────────────────

#[test]
fn the_same_panes_in_any_order_agree() {
    let diff = compare(&ids(&["main", "side"]), &ids(&["side", "main"]));
    assert!(diff.agrees);
    assert!(diff.missing.is_empty() && diff.extra.is_empty());
}

#[test]
fn a_pane_not_drawn_is_missing_and_one_not_expected_is_extra() {
    let diff = compare(&ids(&["main", "side", "top"]), &ids(&["main", "old"]));
    assert!(!diff.agrees);
    assert_eq!(diff.missing, ["side", "top"]);
    assert_eq!(diff.extra, ["old"]);
}

#[test]
fn repeats_in_a_report_do_not_count_twice() {
    assert!(compare(&ids(&["main"]), &ids(&["main", "main"])).agrees);
}

// ── unknown is not yes ───────────────────────────────────────────────────────

#[test]
fn with_no_report_nothing_is_known_and_nothing_is_rendered() {
    let reports: Reports<u64> = Reports::new();
    let seen = reports.observe("s", &ids(&["main"]));
    assert_eq!(seen.agrees_everywhere, None);
    assert!(seen.renderers.is_empty());
    assert!(!reports.is_rendered("s", "main"));
}

#[test]
fn a_report_for_another_surface_says_nothing_about_this_one() {
    let mut reports = Reports::new();
    reports.record("c1", "w1", "other", ids(&["main"]), 1u64);
    assert_eq!(
        reports.observe("s", &ids(&["main"])).agrees_everywhere,
        None
    );
    assert!(!reports.is_rendered("s", "main"));
}

// ── agreement ────────────────────────────────────────────────────────────────

#[test]
fn every_renderer_must_agree_for_the_surface_to_agree() {
    let mut reports = Reports::new();
    reports.record("c1", "w1", "s", ids(&["main", "side"]), 1u64);
    assert_eq!(
        reports
            .observe("s", &ids(&["main", "side"]))
            .agrees_everywhere,
        Some(true)
    );
    reports.record("c2", "w2", "s", ids(&["main"]), 2u64);
    let seen = reports.observe("s", &ids(&["main", "side"]));
    assert_eq!(seen.agrees_everywhere, Some(false));
    assert_eq!(seen.renderers.len(), 2);
    assert_eq!(seen.renderers[1].renderer, "w2");
    assert_eq!(seen.renderers[1].diff.missing, ["side"]);
    assert_eq!(seen.renderers[1].reported_at, 2);
}

#[test]
fn renderers_are_listed_in_a_stable_order() {
    let mut reports = Reports::new();
    reports.record("c", "w2", "s", ids(&["main"]), 1u64);
    reports.record("c", "w1", "s", ids(&["main"]), 1u64);
    let names: Vec<String> = reports
        .for_surface("s")
        .into_iter()
        .map(|(renderer, _)| renderer)
        .collect();
    assert_eq!(names, ["w1", "w2"]);
}

#[test]
fn a_pane_is_rendered_when_any_renderer_lists_it() {
    let mut reports = Reports::new();
    reports.record("c1", "w1", "s", ids(&["main"]), 1u64);
    reports.record("c2", "w2", "s", ids(&["main", "side"]), 1u64);
    assert!(reports.is_rendered("s", "side"));
    assert!(!reports.is_rendered("s", "top"));
}

// ── only the latest report ───────────────────────────────────────────────────

#[test]
fn a_new_report_replaces_the_renderers_last_one_for_that_surface() {
    let mut reports = Reports::new();
    reports.record("c1", "w1", "s", ids(&["main", "old"]), 1u64);
    reports.record("c1", "w1", "s", ids(&["main"]), 2u64);
    let for_s = reports.for_surface("s");
    assert_eq!(for_s.len(), 1);
    assert_eq!(for_s[0].1.pane_ids, ["main"]);
    assert_eq!(for_s[0].1.reported_at, 2);
}

// ── a report dies with its connection ────────────────────────────────────────

#[test]
fn closing_a_connection_drops_the_reports_it_made() {
    let mut reports = Reports::new();
    reports.record("c1", "w1", "s", ids(&["main"]), 1u64);
    reports.record("c2", "w2", "s", ids(&["main"]), 1u64);
    reports.drop_connection("c1");
    let names: Vec<String> = reports
        .for_surface("s")
        .into_iter()
        .map(|(renderer, _)| renderer)
        .collect();
    assert_eq!(names, ["w2"]);
}

#[test]
fn a_renderer_that_reconnected_keeps_its_newer_report_when_the_old_connection_closes() {
    let mut reports = Reports::new();
    reports.record("old", "w1", "s", ids(&["main"]), 1u64);
    reports.record("new", "w1", "s", ids(&["main", "side"]), 2u64);
    reports.drop_connection("old");
    assert!(reports.is_rendered("s", "side"));
}

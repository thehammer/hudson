//! Every placement rule as a test, through the public API, with a toy host:
//! a `board` that stands apart, `report`s and `chart`s about a numbered case,
//! and `note`s that belong to whichever case is current.

use std::collections::{BTreeMap, BTreeSet};

use hudson_core::placement::{
    place, reset_for_subject_change, seed_focus, touch_focus, EvictPolicy, LiveView, Placement,
    PlacementError, PlacementRules, RegionCreateRule, RegionRule, RegionState, Scope, View,
    ViewRule, ViewState,
};
use hudson_core::{Rules, Tree};

#[derive(Debug, Clone, PartialEq)]
enum Toy {
    Board,
    Report(u32),
    Chart(u32),
    Note(&'static str),
}

impl View for Toy {
    type Subject = u32;

    fn kind(&self) -> &str {
        match self {
            Toy::Board => "board",
            Toy::Report(_) => "report",
            Toy::Chart(_) => "chart",
            Toy::Note(_) => "note",
        }
    }

    fn sort_key(&self) -> String {
        match self {
            Toy::Board => String::new(),
            Toy::Report(n) | Toy::Chart(n) => format!("{n:04}"),
            Toy::Note(name) => name.to_string(),
        }
    }

    fn label(&self) -> String {
        match self {
            Toy::Board => "Board".into(),
            Toy::Report(_) => "Report".into(),
            Toy::Chart(_) => "Chart".into(),
            Toy::Note(name) => name.to_string(),
        }
    }

    fn scope(&self) -> Scope<u32> {
        match self {
            Toy::Board => Scope::Standing,
            Toy::Report(n) | Toy::Chart(n) => Scope::Subject(*n),
            Toy::Note(_) => Scope::Current,
        }
    }
}

fn view_rule(order: u32) -> ViewRule {
    ViewRule {
        region: "detail".into(),
        order,
        pane: None,
        pinned: false,
    }
}

fn rules(cap: Option<usize>) -> PlacementRules {
    PlacementRules {
        regions: BTreeMap::from([(
            "detail".to_string(),
            RegionRule {
                tabbed: true,
                pane: None,
                pane_prefix: Some("detail".into()),
                tab_cap: cap,
                evict: Some(EvictPolicy::LeastRecentlyFocusedUnpinned),
                create: vec![RegionCreateRule {
                    relative_to: "main".into(),
                    position: "split_above".into(),
                    ratios: vec![0.6, 0.4],
                }],
            },
        )]),
        views: BTreeMap::from([
            (
                "board".to_string(),
                ViewRule {
                    pane: Some("board".into()),
                    pinned: true,
                    ..view_rule(0)
                },
            ),
            ("report".to_string(), view_rule(1)),
            ("chart".to_string(), view_rule(2)),
            ("note".to_string(), view_rule(3)),
        ]),
    }
}

/// A surface and what its panes show: the host's side of the engine. `shows`
/// keeps `(pane, view)`; focus order is the order shows happened in.
struct Surface {
    tree: Tree,
    shows: Vec<(String, Toy)>,
    focus: Vec<String>,
}

impl Surface {
    fn new() -> Self {
        Surface {
            tree: Tree::leaf("main"),
            shows: Vec::new(),
            focus: Vec::new(),
        }
    }

    fn state(&self, rules: &PlacementRules) -> ViewState<Toy> {
        let mut regions = BTreeMap::new();
        for name in rules.regions.keys() {
            let Some(Tree::Tabs {
                children, active, ..
            }) = self.tree.region(name)
            else {
                continue;
            };
            let tabs = children
                .iter()
                .flat_map(|c| c.pane_ids())
                .map(|pane_id| {
                    let view = self
                        .shows
                        .iter()
                        .find(|(p, _)| p == &pane_id)
                        .map(|(_, v)| v.clone());
                    let pinned = view
                        .as_ref()
                        .is_some_and(|v| rules.views.get(v.kind()).is_some_and(|r| r.pinned));
                    let lru_rank =
                        self.focus.iter().position(|p| p == &pane_id).unwrap_or(0) as u64;
                    LiveView {
                        pane_id,
                        view,
                        pinned,
                        lru_rank,
                    }
                })
                .collect();
            regions.insert(
                name.clone(),
                RegionState {
                    tabs,
                    active: Some(*active),
                },
            );
        }
        ViewState {
            regions,
            taken_pane_ids: self.tree.pane_ids().into_iter().collect(),
        }
    }

    fn show(&mut self, rules: &PlacementRules, view: Toy) -> Placement {
        let placement = place(rules, &self.state(rules), &view).expect("placed");
        placement.apply(&mut self.tree).expect("applied");
        Rules::new("main")
            .validate(&self.tree)
            .expect("a valid tree");
        let closed = placement.closed_panes();
        self.shows
            .retain(|(p, _)| !closed.contains(p) && p != &placement.pane_id);
        self.shows.push((placement.pane_id.clone(), view));
        let live = self.tree.pane_ids();
        touch_focus(&mut self.focus, &live, &placement.pane_id);
        placement
    }

    fn tabs(&self) -> Vec<String> {
        match self.tree.region("detail") {
            Some(node) => node.pane_ids(),
            None => Vec::new(),
        }
    }

    fn labels(&self) -> Vec<String> {
        match self.tree.region("detail") {
            Some(Tree::Tabs { labels, .. }) => labels.clone(),
            _ => Vec::new(),
        }
    }
}

// ── a home region ────────────────────────────────────────────────────────────

#[test]
fn the_first_show_creates_the_region_beside_a_live_pane() {
    let rules = rules(None);
    let mut surface = Surface::new();
    let placement = surface.show(&rules, Toy::Report(7));
    assert!(placement.create_region.is_some());
    assert_eq!(placement.pane_id, "detail.0");
    assert_eq!(surface.tree.pane_ids(), ["detail.0", "main"]);
    let Tree::Split { ratios, .. } = &surface.tree else {
        panic!("a split");
    };
    assert_eq!(ratios, &[0.6, 0.4]);
}

#[test]
fn a_region_that_cannot_be_created_refuses_the_show() {
    let rules = rules(None);
    let state: ViewState<Toy> = ViewState {
        regions: BTreeMap::new(),
        taken_pane_ids: BTreeSet::from(["elsewhere".to_string()]),
    };
    assert_eq!(
        place(&rules, &state, &Toy::Report(1)),
        Err(PlacementError::RegionNotCreatable("detail".into()))
    );
}

#[test]
fn a_kind_the_rules_do_not_place_is_refused() {
    let mut rules = rules(None);
    rules.views.remove("note");
    let state: ViewState<Toy> = ViewState::default();
    assert_eq!(
        place(&rules, &state, &Toy::Note("x")),
        Err(PlacementError::UnknownViewKind("note".into()))
    );
}

// ── one view, one tab ────────────────────────────────────────────────────────

#[test]
fn showing_a_live_view_again_reuses_its_tab_and_brings_it_to_the_front() {
    let rules = rules(None);
    let mut surface = Surface::new();
    surface.show(&rules, Toy::Report(7));
    surface.show(&rules, Toy::Chart(7));
    let again = surface.show(&rules, Toy::Report(7));
    assert!(again.reused);
    assert_eq!(again.pane_id, "detail.0");
    assert_eq!(surface.tabs(), ["detail.0", "detail.1"]);
    assert!(matches!(
        surface.tree.region("detail"),
        Some(Tree::Tabs { active: 0, .. })
    ));
}

// ── position follows content ─────────────────────────────────────────────────

#[test]
fn tab_order_follows_kind_then_sort_key_never_arrival() {
    let rules = rules(None);
    let mut a = Surface::new();
    for view in [
        Toy::Note("zeta"),
        Toy::Chart(7),
        Toy::Note("alpha"),
        Toy::Board,
        Toy::Report(7),
    ] {
        a.show(&rules, view);
    }
    assert_eq!(a.labels(), ["Board", "Report", "Chart", "alpha", "zeta"]);

    let mut b = Surface::new();
    for view in [
        Toy::Report(7),
        Toy::Board,
        Toy::Note("alpha"),
        Toy::Chart(7),
        Toy::Note("zeta"),
    ] {
        b.show(&rules, view);
    }
    assert_eq!(b.labels(), a.labels());
}

#[test]
fn a_view_with_a_fixed_pane_takes_exactly_that_id() {
    let rules = rules(None);
    let mut surface = Surface::new();
    assert_eq!(surface.show(&rules, Toy::Board).pane_id, "board");
}

#[test]
fn a_fixed_pane_id_held_by_something_else_refuses_the_show() {
    let rules = rules(None);
    let state: ViewState<Toy> = ViewState {
        regions: BTreeMap::new(),
        taken_pane_ids: BTreeSet::from(["main".to_string(), "board".to_string()]),
    };
    assert_eq!(
        place(&rules, &state, &Toy::Board),
        Err(PlacementError::PaneIdTaken("board".into()))
    );
}

#[test]
fn a_new_tab_takes_the_smallest_free_number() {
    let rules = rules(None);
    let mut surface = Surface::new();
    surface.show(&rules, Toy::Note("a"));
    surface.show(&rules, Toy::Note("b"));
    assert_eq!(surface.tabs(), ["detail.0", "detail.1"]);
}

// ── the cap ──────────────────────────────────────────────────────────────────

#[test]
fn a_full_region_evicts_the_least_recently_focused_tab() {
    let rules = rules(Some(3));
    let mut surface = Surface::new();
    surface.show(&rules, Toy::Note("a"));
    surface.show(&rules, Toy::Note("b"));
    surface.show(&rules, Toy::Note("c"));
    surface.show(&rules, Toy::Note("a")); // a is recent again; b is the oldest
    let placement = surface.show(&rules, Toy::Note("d"));
    assert_eq!(placement.evicted.as_deref(), Some("detail.1"));
    assert_eq!(surface.labels(), ["a", "c", "d"]);
}

#[test]
fn the_cap_never_evicts_a_pinned_tab_or_the_one_in_front() {
    let rules = rules(Some(2));
    let mut surface = Surface::new();
    surface.show(&rules, Toy::Board);
    surface.show(&rules, Toy::Note("a"));
    // Board is pinned and `a` is in front: nothing can go, so the region runs
    // one over.
    let placement = surface.show(&rules, Toy::Note("b"));
    assert_eq!(placement.evicted, None);
    assert_eq!(surface.labels(), ["Board", "a", "b"]);
}

// ── a new subject ────────────────────────────────────────────────────────────

#[test]
fn a_view_of_another_subject_closes_the_old_subjects_views() {
    let rules = rules(None);
    let mut surface = Surface::new();
    surface.show(&rules, Toy::Board);
    surface.show(&rules, Toy::Report(7));
    surface.show(&rules, Toy::Chart(7));
    surface.show(&rules, Toy::Note("a"));
    let placement = surface.show(&rules, Toy::Report(8));
    // Case 7's report and chart close, and so does the note that followed
    // case 7. The board stands.
    assert_eq!(placement.reset_closed, ["detail.0", "detail.1", "detail.2"]);
    assert_eq!(surface.labels(), ["Board", "Report"]);
}

#[test]
fn a_view_of_the_same_subject_closes_nothing() {
    let rules = rules(None);
    let mut surface = Surface::new();
    surface.show(&rules, Toy::Report(7));
    surface.show(&rules, Toy::Note("a"));
    assert!(surface.show(&rules, Toy::Chart(7)).reset_closed.is_empty());
}

#[test]
fn a_view_that_follows_the_current_subject_changes_no_subject() {
    let rules = rules(None);
    let mut surface = Surface::new();
    surface.show(&rules, Toy::Report(7));
    assert!(surface.show(&rules, Toy::Note("a")).reset_closed.is_empty());
}

#[test]
fn when_the_subject_changes_outside_a_show_the_stale_views_are_named() {
    let rules = rules(None);
    let mut surface = Surface::new();
    surface.show(&rules, Toy::Board);
    surface.show(&rules, Toy::Report(7));
    surface.show(&rules, Toy::Note("a"));
    let state = surface.state(&rules);
    // Still case 7: only the follower is stale.
    assert_eq!(
        reset_for_subject_change(&rules, &state, Some(&7)),
        ["detail.1"]
    );
    // Another case, or none: the report goes too. The board never does.
    assert_eq!(
        reset_for_subject_change(&rules, &state, Some(&8)),
        ["detail.0", "detail.1"]
    );
    assert_eq!(
        reset_for_subject_change(&rules, &state, None),
        ["detail.0", "detail.1"]
    );
}

// ── tabs the host does not recognise ─────────────────────────────────────────

#[test]
fn a_tab_that_holds_no_view_is_kept_ordered_last_and_labelled_by_its_pane() {
    let rules = rules(None);
    let mut surface = Surface::new();
    surface.show(&rules, Toy::Report(7));
    // A tab somebody added by hand: in the region, shown by nobody.
    let tabs = vec![
        ("detail.0".to_string(), "Report".to_string()),
        ("scratch".to_string(), "whatever".to_string()),
    ];
    assert!(surface
        .tree
        .replace_region("detail", Tree::region_tabs("detail", &tabs, 0)));
    surface.show(&rules, Toy::Note("a"));
    assert_eq!(surface.tabs(), ["detail.0", "detail.1", "scratch"]);
    assert_eq!(surface.labels(), ["Report", "a", "scratch"]);
    // A change of subject leaves it alone.
    let placement = surface.show(&rules, Toy::Report(8));
    assert!(!placement.reset_closed.contains(&"scratch".to_string()));
}

// ── a region that is not tabbed ──────────────────────────────────────────────

fn untabbed_rules() -> PlacementRules {
    let mut rules = rules(None);
    rules.regions.insert(
        "side".to_string(),
        RegionRule {
            tabbed: false,
            pane: Some("side".into()),
            pane_prefix: None,
            tab_cap: None,
            evict: None,
            create: vec![RegionCreateRule {
                relative_to: "main".into(),
                position: "split_right".into(),
                ratios: vec![0.7, 0.3],
            }],
        },
    );
    rules.views.insert(
        "board".to_string(),
        ViewRule {
            region: "side".into(),
            order: 0,
            pane: None,
            pinned: false,
        },
    );
    rules
}

#[test]
fn a_region_that_is_not_tabbed_is_one_plain_pane() {
    let rules = untabbed_rules();
    let state: ViewState<Toy> = ViewState {
        regions: BTreeMap::new(),
        taken_pane_ids: BTreeSet::from(["main".to_string()]),
    };
    let placement = place(&rules, &state, &Toy::Board).unwrap();
    assert!(!placement.tabbed);
    let mut tree = Tree::leaf("main");
    placement.apply(&mut tree).unwrap();
    assert_eq!(tree.pane_ids(), ["main", "side"]);
    assert!(tree.is_top_level_leaf("side"));
}

#[test]
fn a_region_that_is_not_tabbed_refuses_a_different_kind_of_view() {
    let mut rules = untabbed_rules();
    rules.views.insert(
        "note".to_string(),
        ViewRule {
            region: "side".into(),
            order: 1,
            pane: None,
            pinned: false,
        },
    );
    let state = ViewState {
        regions: BTreeMap::from([(
            "side".to_string(),
            RegionState {
                tabs: vec![LiveView {
                    pane_id: "side".into(),
                    view: Some(Toy::Board),
                    pinned: false,
                    lru_rank: 0,
                }],
                active: Some(0),
            },
        )]),
        taken_pane_ids: BTreeSet::from(["main".to_string(), "side".to_string()]),
    };
    assert_eq!(
        place(&rules, &state, &Toy::Note("a")),
        Err(PlacementError::RegionNotTabbed("side".into()))
    );
    let again = place(&rules, &state, &Toy::Board).unwrap();
    assert!(again.reused);
    assert_eq!(again.pane_id, "side");
}

// ── determinism ──────────────────────────────────────────────────────────────

#[test]
fn the_same_shows_from_the_same_start_build_the_same_tree() {
    let rules = rules(Some(4));
    let run = || {
        let mut surface = Surface::new();
        for view in [
            Toy::Board,
            Toy::Report(7),
            Toy::Note("b"),
            Toy::Chart(7),
            Toy::Note("a"),
            Toy::Report(7),
            Toy::Note("c"),
            Toy::Report(8),
        ] {
            surface.show(&rules, view);
        }
        serde_json::to_string(&surface.tree).unwrap()
    };
    assert_eq!(run(), run());
}

// ── applying ─────────────────────────────────────────────────────────────────

#[test]
fn a_placement_that_cannot_be_applied_leaves_the_tree_alone() {
    let rules = rules(None);
    let state: ViewState<Toy> = ViewState {
        regions: BTreeMap::new(),
        taken_pane_ids: BTreeSet::from(["main".to_string()]),
    };
    let placement = place(&rules, &state, &Toy::Report(1)).unwrap();
    // The tree moved on since the decision: `main` is gone.
    let mut tree = Tree::leaf("other");
    assert_eq!(
        placement.apply(&mut tree),
        Err(PlacementError::RegionNotCreatable("detail".into()))
    );
    assert_eq!(tree, Tree::leaf("other"));
}

// ── the rules themselves ─────────────────────────────────────────────────────

#[test]
fn rules_that_could_only_be_guessed_at_are_refused() {
    assert_eq!(rules(None).validate(), Ok(()));

    let mut undeclared = rules(None);
    undeclared.views.get_mut("note").unwrap().region = "nowhere".into();
    let mut no_prefix = rules(None);
    no_prefix.regions.get_mut("detail").unwrap().pane_prefix = None;
    let mut no_pane = rules(None);
    no_pane.regions.get_mut("detail").unwrap().tabbed = false;
    let mut three_ratios = rules(None);
    three_ratios.regions.get_mut("detail").unwrap().create[0].ratios = vec![0.3, 0.3, 0.4];
    let mut bad_position = rules(None);
    bad_position.regions.get_mut("detail").unwrap().create[0].position = "sideways".into();

    for bad in [undeclared, no_prefix, no_pane, three_ratios, bad_position] {
        assert!(matches!(
            bad.validate(),
            Err(PlacementError::InvalidRules(_))
        ));
    }
}

#[test]
fn rules_read_from_data_with_everything_optional_left_out() {
    let rules: PlacementRules = serde_json::from_value(serde_json::json!({
        "regions": { "detail": { "tabbed": true, "pane_prefix": "detail", "tab_cap": 6,
                                 "evict": "least_recently_focused_unpinned" } },
        "views": { "note": { "region": "detail", "order": 3 } }
    }))
    .unwrap();
    assert_eq!(rules.validate(), Ok(()));
    assert!(!rules.views["note"].pinned);
    assert!(rules.regions["detail"].create.is_empty());
}

// ── focus order ──────────────────────────────────────────────────────────────

#[test]
fn touching_a_pane_makes_it_the_most_recent_and_forgets_dead_ones() {
    let live = vec!["a".to_string(), "b".to_string()];
    let mut order = vec!["a".to_string(), "gone".to_string(), "b".to_string()];
    touch_focus(&mut order, &live, "a");
    assert_eq!(order, ["b", "a"]);
}

#[test]
fn panes_never_seen_focused_are_seeded_as_least_recent_in_tab_order() {
    let tabs = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    let mut order = vec!["c".to_string(), "gone".to_string()];
    seed_focus(&mut order, &tabs);
    assert_eq!(order, ["a", "b", "c"]);
    let mut seen = vec!["b".to_string()];
    seed_focus(&mut seen, &tabs);
    assert_eq!(seen, ["a", "c", "b"]);
}

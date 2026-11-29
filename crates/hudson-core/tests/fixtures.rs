//! The shared fixtures in `fixtures/`, checked against the core.
//!
//! The fixtures are the contract for every other implementation of Hudson's
//! layout model (see `fixtures/README.md`). This test is what keeps them
//! true: each file's inputs are run through the core and the results must be
//! what the file says.
//!
//! When behaviour changes on purpose, regenerate the expected results and
//! review the diff:
//!
//! ```sh
//! HUDSON_BLESS=1 cargo test --test fixtures
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use hudson_core::layout::LayoutNode;
use hudson_core::placement::{
    place, LiveView, PlacementRules, RegionState, Scope, View, ViewState,
};
use hudson_core::{Author, Error, PaneDiff, Position, Rules, Tree};
use serde::Deserialize;
use serde_json::{json, Value};

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name)
}

fn load(name: &str) -> Value {
    let text = std::fs::read_to_string(path(name)).expect("a fixture file");
    serde_json::from_str(&text).expect("fixture JSON")
}

/// Compare what the core produced with the file, or rewrite the file when
/// blessing.
fn check(name: &str, produced: Value) {
    if std::env::var_os("HUDSON_BLESS").is_some() {
        let mut text = serde_json::to_string_pretty(&produced).unwrap();
        text.push('\n');
        std::fs::write(path(name), text).expect("write the fixture");
        return;
    }
    assert_eq!(
        load(name),
        produced,
        "fixtures/{name} no longer says what the core does; if the change is \
         intended, run HUDSON_BLESS=1 cargo test --test fixtures and review the diff"
    );
}

/// A value as it reads back from its own JSON text. Ratios are 32-bit, and
/// only their text form is the short one a person would write (`0.6`, not
/// `0.6000000238418579`).
fn as_written<T: serde::Serialize>(value: &T) -> Value {
    serde_json::from_str(&serde_json::to_string(value).unwrap()).unwrap()
}

fn tree_of(value: &Value) -> Tree {
    serde_json::from_value(value.clone()).expect("a tree")
}

fn name_of(case: &Value) -> Value {
    case["name"].clone()
}

// ── trees ────────────────────────────────────────────────────────────────────

#[test]
fn trees_read_back_as_written_and_list_their_panes_in_order() {
    let mut out = Vec::new();
    for case in load("trees.json").as_array().unwrap() {
        let tree = tree_of(&case["tree"]);
        out.push(json!({
            "name": name_of(case),
            "tree": as_written(&tree),
            "pane_ids": tree.pane_ids(),
        }));
    }
    check("trees.json", Value::Array(out));
}

// ── layouts written by hand ──────────────────────────────────────────────────

#[test]
fn hand_written_layouts_become_the_trees_they_describe() {
    let mut out = Vec::new();
    for case in load("layouts.json").as_array().unwrap() {
        let layout: LayoutNode = serde_json::from_value(case["layout"].clone()).expect("a layout");
        out.push(json!({
            "name": name_of(case),
            "layout": case["layout"],
            "tree": as_written(&layout.to_tree()),
        }));
    }
    check("layouts.json", Value::Array(out));
}

// ── changes of layout ────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct RulesData {
    anchor: String,
    #[serde(default)]
    reserved_prefix: Option<String>,
    #[serde(default)]
    protected: Option<BTreeSet<String>>,
    #[serde(default)]
    min_protected_share: f32,
    #[serde(default)]
    pinned: Option<String>,
}

impl RulesData {
    fn rules(&self) -> Rules<'_> {
        Rules {
            anchor: &self.anchor,
            reserved_prefix: self.reserved_prefix.as_deref(),
            protected: self.protected.as_ref(),
            min_protected_share: self.min_protected_share,
            pinned: self.pinned.as_deref(),
        }
    }
}

fn author_of(step: &Value) -> Author {
    match step["author"].as_str() {
        Some("host") => Author::Host,
        Some("agent") => Author::Agent,
        other => panic!("author must be host or agent, not {other:?}"),
    }
}

/// One step against `tree`: the new tree, or the rule it broke. `Ok(None)` is
/// a removal that found nothing to remove.
fn step(rules: &Rules<'_>, tree: &Tree, step: &Value) -> Result<Option<Tree>, Error> {
    let text = |key: &str| {
        step[key]
            .as_str()
            .unwrap_or_else(|| panic!("step needs `{key}`"))
    };
    match text("op") {
        "create_pane" => {
            let pane_id = text("pane_id");
            if author_of(step) == Author::Agent && rules.is_reserved(pane_id) {
                return Err(Error::ReservedPaneId);
            }
            let position = Position::parse(text("position")).ok_or(Error::InvalidPosition)?;
            let mut next = tree.clone();
            next.create_pane(pane_id, position, text("relative_to"))?;
            Ok(Some(next))
        }
        "apply" => rules
            .apply(tree, &step["payload"], author_of(step))
            .map(Some),
        "remove_leaf" => {
            let mut next = tree.clone();
            Ok(next.remove_leaf(text("pane_id")).then_some(next))
        }
        "remove_tab" => {
            let mut next = tree.clone();
            Ok(next.remove_tab(text("pane_id")).then_some(next))
        }
        other => panic!("unknown op `{other}`"),
    }
}

#[test]
fn every_change_gives_the_tree_or_the_refusal_the_fixture_says() {
    let mut out = Vec::new();
    for case in load("changes.json").as_array().unwrap() {
        let data: RulesData = serde_json::from_value(case["rules"].clone()).expect("rules");
        let rules = data.rules();
        let mut tree = tree_of(&case["start"]);
        let mut steps = Vec::new();
        for input in case["steps"].as_array().unwrap() {
            let mut recorded = input.as_object().unwrap().clone();
            let expect = match step(&rules, &tree, input) {
                Ok(Some(next)) => {
                    let diff = PaneDiff::between(&tree.pane_ids(), &next.pane_ids());
                    tree = next;
                    json!({ "tree": as_written(&tree), "removed": diff.removed, "added": diff.added })
                }
                // Nothing to remove: the tree is as it was.
                Ok(None) => json!({ "unchanged": true }),
                // A refusal changes nothing either.
                Err(e) => json!({ "error": e.code() }),
            };
            recorded.insert("expect".into(), expect);
            steps.push(Value::Object(recorded));
        }
        out.push(json!({
            "name": name_of(case),
            "rules": case["rules"],
            "start": case["start"],
            "steps": steps,
        }));
    }
    check("changes.json", Value::Array(out));
}

// ── placement ────────────────────────────────────────────────────────────────

/// A view as a fixture writes it. Two are the same view when their kind and
/// key match.
#[derive(Debug, Clone, Deserialize)]
struct DataView {
    kind: String,
    key: String,
    label: String,
    scope: ScopeData,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ScopeData {
    Subject(String),
    Current,
    Standing,
}

impl PartialEq for DataView {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind && self.key == other.key
    }
}

impl View for DataView {
    type Subject = String;

    fn kind(&self) -> &str {
        &self.kind
    }

    fn sort_key(&self) -> String {
        self.key.clone()
    }

    fn label(&self) -> String {
        self.label.clone()
    }

    fn scope(&self) -> Scope<String> {
        match &self.scope {
            ScopeData::Subject(s) => Scope::Subject(s.clone()),
            ScopeData::Current => Scope::Current,
            ScopeData::Standing => Scope::Standing,
        }
    }
}

#[derive(Deserialize)]
struct TabData {
    pane_id: String,
    view: Option<DataView>,
    pinned: bool,
    lru_rank: u64,
}

#[derive(Deserialize)]
struct RegionData {
    tabs: Vec<TabData>,
    active: Option<usize>,
}

#[derive(Deserialize)]
struct StateData {
    regions: BTreeMap<String, RegionData>,
    taken_pane_ids: BTreeSet<String>,
}

impl StateData {
    fn state(self) -> ViewState<DataView> {
        ViewState {
            regions: self
                .regions
                .into_iter()
                .map(|(name, region)| {
                    let tabs = region
                        .tabs
                        .into_iter()
                        .map(|t| LiveView {
                            pane_id: t.pane_id,
                            view: t.view,
                            pinned: t.pinned,
                            lru_rank: t.lru_rank,
                        })
                        .collect();
                    (
                        name,
                        RegionState {
                            tabs,
                            active: region.active,
                        },
                    )
                })
                .collect(),
            taken_pane_ids: self.taken_pane_ids,
        }
    }
}

#[test]
fn every_show_lands_where_the_fixture_says() {
    let file = load("placements.json");
    let mut cases = Vec::new();
    for case in file["cases"].as_array().unwrap() {
        let rules_value = case.get("rules").unwrap_or(&file["rules"]);
        let rules: PlacementRules = serde_json::from_value(rules_value.clone()).expect("rules");
        assert_eq!(rules.validate(), Ok(()), "{}", case["name"]);
        let state: StateData = serde_json::from_value(case["state"].clone()).expect("state");
        let view: DataView = serde_json::from_value(case["view"].clone()).expect("view");

        let mut recorded = case.as_object().unwrap().clone();
        let expect = match place(&rules, &state.state(), &view) {
            Ok(placement) => {
                let mut expect = json!({ "placement": as_written(&placement) });
                if let Some(start) = case.get("apply_to") {
                    let mut tree = tree_of(start);
                    placement
                        .apply(&mut tree)
                        .expect("the placement fits its tree");
                    expect["tree"] = as_written(&tree);
                }
                expect
            }
            Err(e) => json!({ "error": e.code() }),
        };
        recorded.insert("expect".into(), expect);
        cases.push(Value::Object(recorded));
    }
    check(
        "placements.json",
        json!({ "rules": file["rules"], "cases": cases }),
    );
}

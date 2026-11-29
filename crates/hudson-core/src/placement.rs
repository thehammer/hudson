//! Placement: where a view lands when an agent says "show this".
//!
//! An agent should not have to place every pane by hand. A host declares
//! **regions** (named tabs nodes, or single panes) and says which kind of view
//! lives in which; an agent names a view; and one pure function, [`place`],
//! decides where it goes:
//!
//! ```text
//! place(&PlacementRules, &ViewState<V>, &V) -> Result<Placement, PlacementError>
//! ```
//!
//! The answer is an intent, not a mutation. [`Placement::apply`] transcribes
//! it into a tree, which the host then checks against its [`crate::Rules`]
//! like any other layout.
//!
//! What the engine guarantees:
//!
//! * **A home region.** Every kind of view has one region. If the region is
//!   not in the tree yet, the placement says how to create it.
//! * **One view, one tab.** Showing a view that is already live reuses its
//!   tab and brings it to the front. Never a duplicate.
//! * **Position follows content.** A new tab lands where its kind's `order`
//!   puts it, then by the view's own sort key; never by arrival order.
//! * **A cap, with a stated victim.** A full region evicts the least recently
//!   focused tab that is neither in front nor pinned, and says which.
//! * **The shown view is in front.** Always, new or reused.
//! * **A new subject clears the old one.** When a view names a different
//!   subject from the ones on screen, the views that belonged to the old
//!   subject close (see [`Scope`]).
//! * **Determinism.** The same shows from the same start give the same tabs,
//!   order, ids and front tab. No clock, no randomness, no hash order.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::tree::{Position, Tree};

// ── the rules, as data ───────────────────────────────────────────────────────

/// The whole rule set: which regions exist and where each kind of view goes.
/// Everything the engine knows besides the current state and the request.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PlacementRules {
    /// Region name to its rule. Ordered, so iteration is stable.
    pub regions: BTreeMap<String, RegionRule>,
    /// Kind of view to where it goes.
    pub views: BTreeMap<String, ViewRule>,
}

/// One region's rule.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RegionRule {
    /// Whether the region hosts several views with one in front. A region
    /// that is not tabbed holds at most one view.
    #[serde(default)]
    pub tabbed: bool,
    /// The pane id a region that is not tabbed occupies. Required for one;
    /// ignored for a tabbed region.
    #[serde(default)]
    pub pane: Option<String>,
    /// A tabbed region's new panes are named `<pane_prefix>.<n>`.
    #[serde(default)]
    pub pane_prefix: Option<String>,
    /// The most tabs the region holds. `None`: no limit.
    #[serde(default)]
    pub tab_cap: Option<usize>,
    /// How a full region picks the tab to close. `None`: never; the cap is
    /// then exceeded.
    #[serde(default)]
    pub evict: Option<EvictPolicy>,
    /// Ordered candidates for creating the region when the tree lacks it. The
    /// first whose `relative_to` names a live pane wins.
    #[serde(default)]
    pub create: Vec<RegionCreateRule>,
}

/// How a full region picks its victim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvictPolicy {
    /// The least recently focused tab that is neither in front nor pinned.
    LeastRecentlyFocusedUnpinned,
}

/// One candidate for bringing a region into existence: split `relative_to`
/// and put the region on the side `position` names.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RegionCreateRule {
    /// The pane to split.
    pub relative_to: String,
    /// `split_left`, `split_right`, `split_above` or `split_below`.
    pub position: String,
    /// Ratios of the resulting split, in child order. Exactly two.
    pub ratios: Vec<f32>,
}

/// One kind of view's home region and tab order.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ViewRule {
    /// The kind's one home region.
    pub region: String,
    /// The kind's position among the region's tabs. Lower sorts first.
    pub order: u32,
    /// A fixed pane id for this view, in place of a generated one.
    #[serde(default)]
    pub pane: Option<String>,
    /// Never evicted by the cap.
    #[serde(default)]
    pub pinned: bool,
}

impl PlacementRules {
    /// The rule for a kind of view.
    pub fn view(&self, kind: &str) -> Result<&ViewRule, PlacementError> {
        self.views
            .get(kind)
            .ok_or_else(|| PlacementError::UnknownViewKind(kind.to_string()))
    }

    /// The rule for a region.
    pub fn region(&self, region: &str) -> Result<&RegionRule, PlacementError> {
        self.regions
            .get(region)
            .ok_or_else(|| PlacementError::UnknownRegion(region.to_string()))
    }

    /// Refuse a rule set the engine could only act on by guessing: a view
    /// whose home region is not declared, a region that is not tabbed and has
    /// no pane id, a tabbed region with no pane prefix, or a creation
    /// candidate that is not a two-way split at a known position.
    pub fn validate(&self) -> Result<(), PlacementError> {
        for (name, view) in &self.views {
            if !self.regions.contains_key(&view.region) {
                return Err(PlacementError::InvalidRules(format!(
                    "view `{name}` names region `{}`, which is not declared",
                    view.region
                )));
            }
        }
        for (name, region) in &self.regions {
            if region.tabbed {
                if region.pane_prefix.is_none() {
                    return Err(PlacementError::InvalidRules(format!(
                        "tabbed region `{name}` needs a `pane_prefix`"
                    )));
                }
            } else if region.pane.is_none() {
                return Err(PlacementError::InvalidRules(format!(
                    "untabbed region `{name}` needs a `pane`"
                )));
            }
            for rule in &region.create {
                if rule.ratios.len() != 2 {
                    return Err(PlacementError::InvalidRules(format!(
                        "region `{name}`: a create rule needs exactly two ratios"
                    )));
                }
                if Position::parse(&rule.position).is_none() {
                    return Err(PlacementError::InvalidRules(format!(
                        "region `{name}`: `{}` is not a split position",
                        rule.position
                    )));
                }
            }
        }
        Ok(())
    }
}

// ── what a host's views tell the engine ──────────────────────────────────────

/// How a view relates to the subject a region is about.
///
/// A region often holds "what we are looking at about *this* thing": one
/// review, one incident, one order. Showing a view of a different thing is
/// the moment that changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope<S> {
    /// The view is of this subject. It survives while the subject is current.
    Subject(S),
    /// The view names no subject of its own: it belongs to whichever subject
    /// is current, and closes when that changes.
    Current,
    /// The view belongs to no subject and survives every change.
    Standing,
}

/// A host's view, as far as placement needs to know it. Two views are the
/// same view when they are equal: equality is identity, and should leave out
/// anything that only says where in the view to look.
pub trait View: PartialEq {
    /// What a region can be about. `()` for a host with no such notion.
    type Subject: PartialEq;

    /// The kind of view: the key its [`ViewRule`] is filed under.
    fn kind(&self) -> &str;

    /// Orders views of the same kind, so a tab's place is decided by what it
    /// holds.
    fn sort_key(&self) -> String;

    /// The tab's caption.
    fn label(&self) -> String;

    /// How the view relates to a region's subject.
    fn scope(&self) -> Scope<Self::Subject>;

    /// The caption of a tab that holds none of the host's views. By default
    /// its pane id.
    fn unrecognised_label(pane_id: &str) -> String {
        pane_id.to_string()
    }
}

// ── the state the engine reasons over ────────────────────────────────────────

/// One live tab of a region.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveView<V> {
    pub pane_id: String,
    /// `None` for a pane that holds none of the host's views (one an agent
    /// made by hand, say). Such a tab is never reused, having no identity to
    /// match, but is still counted, ordered and evictable.
    pub view: Option<V>,
    /// Pinned tabs are never evicted.
    pub pinned: bool,
    /// Higher is more recently focused.
    pub lru_rank: u64,
}

impl<V: View> LiveView<V> {
    /// The tab's caption: its view's, or the caption of a tab that holds
    /// none of the host's views.
    pub fn label(&self) -> String {
        match &self.view {
            Some(v) => v.label(),
            None => V::unrecognised_label(&self.pane_id),
        }
    }
}

/// One region's current contents.
#[derive(Debug, Clone, PartialEq)]
pub struct RegionState<V> {
    /// The tabs, in display order. A region that is not tabbed holds at most
    /// one.
    pub tabs: Vec<LiveView<V>>,
    /// Index into `tabs` of the one in front. `None` for an empty region.
    pub active: Option<usize>,
}

impl<V> Default for RegionState<V> {
    fn default() -> Self {
        RegionState {
            tabs: Vec::new(),
            active: None,
        }
    }
}

/// Everything the engine knows about a surface. Derived by the host from its
/// tree and from what its panes show; never stored.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewState<V> {
    /// Region name to contents. A region absent from the map is not in the
    /// tree yet and must be created before anything can land in it.
    pub regions: BTreeMap<String, RegionState<V>>,
    /// Every pane id live anywhere on the surface. A new tab takes the
    /// smallest unused `<prefix>.<n>` against this set, which keeps naming a
    /// function of state.
    pub taken_pane_ids: BTreeSet<String>,
}

impl<V> Default for ViewState<V> {
    fn default() -> Self {
        ViewState {
            regions: BTreeMap::new(),
            taken_pane_ids: BTreeSet::new(),
        }
    }
}

impl<V> ViewState<V> {
    /// The region's contents, or `None` when it does not exist yet.
    pub fn region(&self, name: &str) -> Option<&RegionState<V>> {
        self.regions.get(name)
    }
}

// ── the decision ─────────────────────────────────────────────────────────────

/// How a region that does not exist yet is brought into being.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegionCreation {
    /// The pane to split.
    pub relative_to: String,
    /// `split_left`, `split_right`, `split_above` or `split_below`.
    pub position: String,
    /// Ratios of the resulting split, in child order.
    pub ratios: Vec<f32>,
}

/// Where a view lands, and everything that has to change for it to land
/// there. It describes the region's whole resulting state, not a diff, so
/// applying it decides nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    /// The region the view landed in.
    pub region: String,
    /// The pane the view landed on, reused or newly named.
    pub pane_id: String,
    /// True when a live tab was reused.
    pub reused: bool,
    /// The pane evicted to make room, if any.
    pub evicted: Option<String>,
    /// How to create the region first, when the tree lacks it.
    pub create_region: Option<RegionCreation>,
    /// The region's resulting tab order.
    pub tab_order: Vec<String>,
    /// One caption per entry of `tab_order`.
    pub labels: Vec<String>,
    /// Index of `pane_id` in `tab_order`. This tab is in front.
    pub tab_index: usize,
    /// Panes closed because the region's subject changed. Disjoint from
    /// `evicted`.
    pub reset_closed: Vec<String>,
    /// Whether the region is tabbed. One that is not is a plain leaf.
    pub tabbed: bool,
}

impl Placement {
    /// Every pane this placement closes: the subject change's and the cap's.
    pub fn closed_panes(&self) -> Vec<String> {
        let mut out = self.reset_closed.clone();
        out.extend(self.evicted.clone());
        out
    }

    /// Transcribe the placement into `tree`: create the region if it must be
    /// created, else replace its tabs. A region that is not tabbed and
    /// already exists needs no change. On an error the tree is unchanged.
    pub fn apply(&self, tree: &mut Tree) -> Result<(), PlacementError> {
        let tabs: Vec<(String, String)> = self
            .tab_order
            .iter()
            .cloned()
            .zip(self.labels.iter().cloned())
            .collect();

        match &self.create_region {
            Some(creation) => {
                let position = Position::parse(&creation.position).ok_or_else(|| {
                    PlacementError::InvalidRules(format!(
                        "`{}` is not a split position",
                        creation.position
                    ))
                })?;
                let node = if self.tabbed {
                    Tree::region_tabs(&self.region, &tabs, self.tab_index)
                } else {
                    Tree::leaf(self.pane_id.clone())
                };
                if !tree.insert_beside(&creation.relative_to, position, &creation.ratios, node) {
                    return Err(PlacementError::RegionNotCreatable(self.region.clone()));
                }
            }
            None if self.tabbed
                && !tree.replace_region(
                    &self.region,
                    Tree::region_tabs(&self.region, &tabs, self.tab_index),
                ) =>
            {
                return Err(PlacementError::RegionNotCreatable(self.region.clone()));
            }
            None => {}
        }
        Ok(())
    }
}

/// Why a view could not be placed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlacementError {
    /// The rules have no entry for this kind of view.
    UnknownViewKind(String),
    /// The rules declare no such region.
    UnknownRegion(String),
    /// A region that is not tabbed already holds a different kind of view.
    RegionNotTabbed(String),
    /// The region does not exist and none of its creation candidates names a
    /// live pane.
    RegionNotCreatable(String),
    /// The view's pane id is already held by something else.
    PaneIdTaken(String),
    /// The rules are malformed; the text says how.
    InvalidRules(String),
}

impl PlacementError {
    /// A stable name for the refusal, for a host or a binding that has to
    /// carry it across a wire.
    pub fn code(&self) -> &'static str {
        match self {
            PlacementError::UnknownViewKind(_) => "unknown_view_kind",
            PlacementError::UnknownRegion(_) => "unknown_region",
            PlacementError::RegionNotTabbed(_) => "region_not_tabbed",
            PlacementError::RegionNotCreatable(_) => "region_not_creatable",
            PlacementError::PaneIdTaken(_) => "pane_id_taken",
            PlacementError::InvalidRules(_) => "invalid_rules",
        }
    }
}

/// Decide where `view` lands. Pure: rules and state in, a decision out.
pub fn place<V: View + Clone>(
    rules: &PlacementRules,
    state: &ViewState<V>,
    view: &V,
) -> Result<Placement, PlacementError> {
    let view_rule = rules.view(view.kind())?;
    let region_name = view_rule.region.clone();
    let region_rule = rules.region(&region_name)?;

    let existing = state.region(&region_name);
    let create_region = match existing {
        Some(_) => None,
        None => Some(creation_for(region_rule, state, &region_name)?),
    };

    if !region_rule.tabbed {
        return place_untabbed(
            state,
            view,
            region_name,
            region_rule,
            view_rule.pane.as_deref(),
            create_region,
        );
    }

    // A view of a different subject from one on screen changes what the
    // region is about. Views of the old subject close, and so do the views
    // that belonged to whichever subject was current.
    let mut tabs: Vec<LiveView<V>> = existing.map(|r| r.tabs.clone()).unwrap_or_default();
    let previously_active_pane = existing
        .and_then(|r| r.active.and_then(|i| r.tabs.get(i)))
        .map(|t| t.pane_id.clone());

    let mut reset_closed = Vec::new();
    if let Scope::Subject(requested) = view.scope() {
        let displaced = tabs.iter().any(|t| {
            t.view
                .as_ref()
                .is_some_and(|v| matches!(v.scope(), Scope::Subject(s) if s != requested))
        });
        if displaced {
            let (kept, closed): (Vec<LiveView<V>>, Vec<LiveView<V>>) =
                tabs.into_iter().partition(|t| match &t.view {
                    Some(v) => match v.scope() {
                        Scope::Subject(s) => s == requested,
                        Scope::Standing => true,
                        Scope::Current => false,
                    },
                    // A tab that holds none of the host's views belongs to no
                    // subject, so a change of subject leaves it alone.
                    None => true,
                });
            reset_closed = closed.into_iter().map(|t| t.pane_id).collect();
            tabs = kept;
        }
    }

    // One view, one tab.
    let matched = tabs
        .iter()
        .position(|t| t.view.as_ref().is_some_and(|v| v == view));

    let label = view.label();

    let mut evicted = None;
    let pane_id;

    if let Some(matched_index) = matched {
        pane_id = tabs[matched_index].pane_id.clone();
    } else {
        pane_id = new_pane_id(region_rule, view_rule.pane.as_deref(), state, &region_name)?;
        // The cap is judged before the insert, against the tabs already
        // there, so "the tab in front" is the one the person was reading and
        // not the one about to take its place.
        if let (Some(cap), Some(policy)) = (region_rule.tab_cap, region_rule.evict) {
            if tabs.len() + 1 > cap {
                evicted = pick_victim(&tabs, previously_active_pane.as_deref(), policy);
            }
        }
        // The victim leaves before the new tab's position is decided, or the
        // new tab would land one place too far along whenever the victim sat
        // before it.
        if let Some(victim) = &evicted {
            tabs.retain(|t| &t.pane_id != victim);
        }
    }

    let mut order: Vec<(String, String)> = tabs
        .iter()
        .map(|t| (t.pane_id.clone(), t.label()))
        .collect();
    let final_index = if matched.is_some() {
        order
            .iter()
            .position(|(id, _)| id == &pane_id)
            .expect("a reused tab is still in the order")
    } else {
        let at = insertion_index(rules, &tabs, view);
        order.insert(at, (pane_id.clone(), label.clone()));
        at
    };
    if matched.is_some() {
        // A reused tab's caption follows the view as shown now, not the
        // caption it was created with.
        order[final_index].1 = label;
    }

    Ok(Placement {
        region: region_name,
        pane_id,
        reused: matched.is_some(),
        evicted,
        create_region,
        tab_order: order.iter().map(|(id, _)| id.clone()).collect(),
        labels: order.into_iter().map(|(_, l)| l).collect(),
        tab_index: final_index,
        reset_closed,
        tabbed: region_rule.tabbed,
    })
}

/// A region that is not tabbed holds exactly one view. A show of a different
/// kind from the one already there is refused; anything else takes the
/// region's single pane over.
fn place_untabbed<V: View>(
    state: &ViewState<V>,
    view: &V,
    region_name: String,
    region_rule: &RegionRule,
    view_rule_pane: Option<&str>,
    create_region: Option<RegionCreation>,
) -> Result<Placement, PlacementError> {
    let occupant = state.region(&region_name).and_then(|r| r.tabs.first());

    let (pane_id, reused) = match occupant {
        Some(tab) => match tab.view.as_ref() {
            Some(v) if v.kind() != view.kind() => {
                return Err(PlacementError::RegionNotTabbed(region_name))
            }
            // The same kind, or a pane that holds none of the host's views:
            // either way this pane is the region, so the view takes it over.
            Some(v) => (tab.pane_id.clone(), v == view),
            None => (tab.pane_id.clone(), false),
        },
        None => (
            new_pane_id(region_rule, view_rule_pane, state, &region_name)?,
            false,
        ),
    };

    Ok(Placement {
        region: region_name,
        pane_id: pane_id.clone(),
        reused,
        evicted: None,
        create_region,
        tab_order: vec![pane_id],
        labels: vec![view.label()],
        tab_index: 0,
        reset_closed: Vec::new(),
        tabbed: false,
    })
}

/// The panes to close because the current subject became `new_subject`
/// (`None`: there is no current subject any more), in region then tab order.
/// A view of another subject closes, a view that followed the current subject
/// closes, a standing view and a tab that holds none of the host's views
/// stay.
pub fn reset_for_subject_change<V: View>(
    rules: &PlacementRules,
    state: &ViewState<V>,
    new_subject: Option<&V::Subject>,
) -> Vec<String> {
    let mut closed = Vec::new();
    for region_name in rules.regions.keys() {
        let Some(region) = state.region(region_name) else {
            continue;
        };
        for tab in &region.tabs {
            let Some(view) = &tab.view else {
                continue;
            };
            let stale = match view.scope() {
                Scope::Subject(s) => new_subject != Some(&s),
                Scope::Current => true,
                Scope::Standing => false,
            };
            if stale {
                closed.push(tab.pane_id.clone());
            }
        }
    }
    closed
}

// ── helpers ──────────────────────────────────────────────────────────────────

/// A new tab's place: `(order, sort key)` ascending.
fn insertion_index<V: View>(rules: &PlacementRules, tabs: &[LiveView<V>], view: &V) -> usize {
    let key_of = |v: Option<&V>| -> (u32, String) {
        match v {
            Some(v) => (
                // A live view whose kind the current rules no longer place
                // sorts last.
                rules
                    .views
                    .get(v.kind())
                    .map(|r| r.order)
                    .unwrap_or(u32::MAX),
                v.sort_key(),
            ),
            None => (u32::MAX, String::new()),
        }
    };
    let mine = key_of(Some(view));
    tabs.iter()
        .position(|t| key_of(t.view.as_ref()) > mine)
        .unwrap_or(tabs.len())
}

/// The cap's victim: the least recently focused tab that is neither in front
/// nor pinned, the earliest tab on a tie. `None` when every tab is pinned or
/// in front: a cap never turns a show into a failure, so the region runs one
/// over.
fn pick_victim<V>(
    tabs: &[LiveView<V>],
    frontmost: Option<&str>,
    policy: EvictPolicy,
) -> Option<String> {
    let EvictPolicy::LeastRecentlyFocusedUnpinned = policy;
    tabs.iter()
        .enumerate()
        .filter(|(_, t)| !t.pinned && Some(t.pane_id.as_str()) != frontmost)
        .min_by_key(|(i, t)| (t.lru_rank, *i))
        .map(|(_, t)| t.pane_id.clone())
}

/// The pane id a new tab gets: the view's fixed id, the region's one pane, or
/// `<prefix>.<n>` for the smallest `n` not taken on the surface.
fn new_pane_id<V>(
    rule: &RegionRule,
    fixed_pane: Option<&str>,
    state: &ViewState<V>,
    region_name: &str,
) -> Result<String, PlacementError> {
    // A live tab of the same view was reused before this point, so a fixed id
    // that is taken is held by something else.
    if let Some(pane) = fixed_pane {
        if state.taken_pane_ids.contains(pane) {
            return Err(PlacementError::PaneIdTaken(pane.to_string()));
        }
        return Ok(pane.to_string());
    }
    if !rule.tabbed {
        let pane = rule
            .pane
            .clone()
            .ok_or_else(|| PlacementError::UnknownRegion(region_name.to_string()))?;
        if state.taken_pane_ids.contains(&pane) && state.region(region_name).is_none() {
            return Err(PlacementError::PaneIdTaken(pane));
        }
        return Ok(pane);
    }
    let prefix = rule
        .pane_prefix
        .as_deref()
        .ok_or_else(|| PlacementError::UnknownRegion(region_name.to_string()))?;
    for n in 0.. {
        let candidate = format!("{prefix}.{n}");
        if !state.taken_pane_ids.contains(&candidate) {
            return Ok(candidate);
        }
    }
    unreachable!("0.. is unbounded")
}

/// The first creation candidate whose `relative_to` names a live pane.
fn creation_for<V>(
    rule: &RegionRule,
    state: &ViewState<V>,
    region_name: &str,
) -> Result<RegionCreation, PlacementError> {
    rule.create
        .iter()
        .find(|c| state.taken_pane_ids.contains(&c.relative_to))
        .map(|c| RegionCreation {
            relative_to: c.relative_to.clone(),
            position: c.position.clone(),
            ratios: c.ratios.clone(),
        })
        .ok_or_else(|| PlacementError::RegionNotCreatable(region_name.to_string()))
}

// ── focus order ──────────────────────────────────────────────────────────────

/// Record `pane_id` as the most recently focused pane in `order` (least
/// recent first), dropping any entry that is not in `live`.
pub fn touch_focus(order: &mut Vec<String>, live: &[String], pane_id: &str) {
    order.retain(|p| live.contains(p) && p != pane_id);
    order.push(pane_id.to_string());
}

/// Bring `order` (least recent first) up to date with a region's tabs: drop
/// what is no longer there, and put panes it has never heard of first, in tab
/// order. A pane never seen focused is less recent than one that was, so a
/// host that lost its focus order evicts in tab order.
pub fn seed_focus(order: &mut Vec<String>, tab_order: &[String]) {
    order.retain(|p| tab_order.contains(p));
    let mut seeded: Vec<String> = tab_order
        .iter()
        .filter(|p| !order.contains(p))
        .cloned()
        .collect();
    seeded.append(order);
    *order = seeded;
}

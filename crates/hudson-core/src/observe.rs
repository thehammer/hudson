//! Observe: what renderers say they actually drew.
//!
//! A host knows the tree it told its renderers to build. It does not know
//! what any of them painted: accepting a change is not the same as the change
//! being on screen. So each renderer reports, per surface, the panes it has
//! materialised, and an agent can ask how that compares with the tree.
//!
//! Three rules shape this module.
//!
//! * **Unknown is not yes.** With no report for a surface, nothing is known
//!   about it. [`Observation::agrees_everywhere`] is then `None`, never
//!   `true`, and no pane counts as rendered.
//! * **Only the latest report means anything.** A renderer's new report for a
//!   surface replaces its last one.
//! * **A report dies with its connection.** A report is dropped when the
//!   connection it arrived on closes, and only then: a renderer that
//!   reconnected and reported again keeps its newer report.
//!
//! Hudson has no clock. A report carries the renderer's own stamp, of
//! whatever type the host uses, and the host works out its age.

use std::collections::{BTreeMap, BTreeSet};

/// One renderer's latest report of the panes it drew for one surface.
#[derive(Debug, Clone, PartialEq)]
pub struct Report<T> {
    /// The pane ids the renderer held for the surface.
    pub pane_ids: Vec<String>,
    /// The renderer's own stamp for this shape, not the host's time of
    /// receipt.
    pub reported_at: T,
    /// The connection the report arrived on. Kept only so that closing a
    /// connection drops exactly the reports it made.
    connection: String,
}

/// How one rendered shape compares with what was expected. Both sides are
/// sets; the lists are sorted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShapeDiff {
    /// Expected panes the renderer did not draw.
    pub missing: Vec<String>,
    /// Panes the renderer drew that were not expected.
    pub extra: Vec<String>,
    /// Whether the two sets are the same.
    pub agrees: bool,
}

/// Compare the panes `expected` on a surface with those a renderer
/// `rendered`. Order and repeats in the inputs do not matter.
pub fn compare(expected: &[String], rendered: &[String]) -> ShapeDiff {
    let expected_set: BTreeSet<&str> = expected.iter().map(String::as_str).collect();
    let rendered_set: BTreeSet<&str> = rendered.iter().map(String::as_str).collect();
    let missing: Vec<String> = expected_set
        .difference(&rendered_set)
        .map(|s| s.to_string())
        .collect();
    let extra: Vec<String> = rendered_set
        .difference(&expected_set)
        .map(|s| s.to_string())
        .collect();
    let agrees = missing.is_empty() && extra.is_empty();
    ShapeDiff {
        missing,
        extra,
        agrees,
    }
}

/// One renderer's side of an [`Observation`].
#[derive(Debug, Clone, PartialEq)]
pub struct Observed<T> {
    /// The renderer that reported.
    pub renderer: String,
    /// What it drew.
    pub rendered: Vec<String>,
    /// Its own stamp for that shape.
    pub reported_at: T,
    /// How that compares with what was expected.
    pub diff: ShapeDiff,
}

/// What every reporting renderer drew for one surface, against what was
/// expected.
#[derive(Debug, Clone, PartialEq)]
pub struct Observation<T> {
    /// The panes the surface's tree has.
    pub expected: Vec<String>,
    /// One entry per renderer that has reported, sorted by renderer.
    pub renderers: Vec<Observed<T>>,
    /// `Some(true)` when every reporting renderer agrees, `Some(false)` when
    /// one does not, and `None` when no renderer has reported: a missing
    /// report is never agreement.
    pub agrees_everywhere: Option<bool>,
}

/// The latest report of every renderer, for every surface. A host holds one
/// in memory; nothing here is meant to be stored, because a report that
/// outlived its host would claim something nobody can still vouch for.
#[derive(Debug, Clone)]
pub struct Reports<T> {
    by_renderer_and_surface: BTreeMap<(String, String), Report<T>>,
}

impl<T> Default for Reports<T> {
    fn default() -> Self {
        Reports {
            by_renderer_and_surface: BTreeMap::new(),
        }
    }
}

impl<T> Reports<T> {
    /// No reports.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record what `renderer` drew for `surface`, replacing its last report
    /// for that surface. `connection` is the host's own name for the
    /// connection the report arrived on.
    pub fn record(
        &mut self,
        connection: &str,
        renderer: &str,
        surface: &str,
        pane_ids: Vec<String>,
        reported_at: T,
    ) {
        self.by_renderer_and_surface.insert(
            (renderer.to_string(), surface.to_string()),
            Report {
                pane_ids,
                reported_at,
                connection: connection.to_string(),
            },
        );
    }

    /// Every renderer's report for `surface`, as `(renderer, report)`, sorted
    /// by renderer. Empty when none has reported, which means unknown.
    pub fn for_surface(&self, surface: &str) -> Vec<(String, &Report<T>)> {
        self.by_renderer_and_surface
            .iter()
            .filter(|((_, s), _)| s == surface)
            .map(|((renderer, _), report)| (renderer.clone(), report))
            .collect()
    }

    /// Whether at least one renderer's latest report for `surface` lists
    /// `pane_id`. No report at all is `false`: an unknown never counts as a
    /// yes. Whether the pane is in the surface's tree is the host's to check.
    pub fn is_rendered(&self, surface: &str, pane_id: &str) -> bool {
        self.for_surface(surface)
            .iter()
            .any(|(_, report)| report.pane_ids.iter().any(|id| id == pane_id))
    }

    /// Drop every report that arrived on `connection`. A report the same
    /// renderer has since sent on another connection stays.
    pub fn drop_connection(&mut self, connection: &str) {
        self.by_renderer_and_surface
            .retain(|_, report| report.connection != connection);
    }
}

impl<T: Clone> Reports<T> {
    /// Compare what every reporting renderer drew for `surface` with the
    /// panes `expected` there.
    pub fn observe(&self, surface: &str, expected: &[String]) -> Observation<T> {
        let renderers: Vec<Observed<T>> = self
            .for_surface(surface)
            .into_iter()
            .map(|(renderer, report)| Observed {
                renderer,
                rendered: report.pane_ids.clone(),
                reported_at: report.reported_at.clone(),
                diff: compare(expected, &report.pane_ids),
            })
            .collect();
        let agrees_everywhere = if renderers.is_empty() {
            None
        } else {
            Some(renderers.iter().all(|r| r.diff.agrees))
        };
        Observation {
            expected: expected.to_vec(),
            renderers,
            agrees_everywhere,
        }
    }
}

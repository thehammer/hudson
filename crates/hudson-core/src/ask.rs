//! Ask: putting a decision in front of a person.
//!
//! An agent asks a question with a closed set of choices and waits. A
//! renderer shows it; a person picks one, or dismisses it; the agent is told.
//! [`Asks`] is the bookkeeping in between, and it keeps four promises.
//!
//! * **One question at a time per surface.** A second question for a surface
//!   that already has one open waits its turn, first in first out. A person
//!   is never shown two decisions for the same surface at once.
//! * **Answered once.** A question resolves exactly once: answered,
//!   dismissed, timed out or cancelled. A second attempt is recognised as
//!   late, not delivered and not mistaken for an unknown question.
//! * **Only an offered choice is an answer.** The answer reaches the agent as
//!   a result it trusts, so an id the question did not offer is refused and
//!   the question stays open. Free text cannot be passed to an agent this
//!   way.
//! * **Nothing is decided for the person.** There is no default and no
//!   automatic answer. A question ends unanswered only because its asker
//!   stopped waiting or its surface went away.
//!
//! This module decides and remembers. It has no clock, makes no ids and
//! tells nobody: a host mints the id, keeps whatever is waiting on the
//! answer, measures the timeout, and delivers each [`Resolution`] it is
//! handed. Who may answer (which device, which person, by what gesture) is
//! the host's rule to enforce before it calls [`Asks::answer`].

use std::collections::{HashMap, HashSet, VecDeque};

/// How a question ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The person picked this choice.
    Answered(String),
    /// The person dismissed the question without choosing.
    Dismissed,
    /// The asker stopped waiting.
    TimedOut,
    /// The surface the question belonged to went away.
    Cancelled,
}

/// One question's end, for the host to deliver to whoever was waiting and to
/// announce to its renderers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    /// The question.
    pub id: String,
    /// The surface it was asked on.
    pub surface: String,
    /// How it ended.
    pub outcome: Outcome,
}

/// A question that just became its surface's open one, with the request the
/// host gave when it was submitted. The host shows it now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened<P> {
    /// The question.
    pub id: String,
    /// What the host submitted with it.
    pub request: P,
}

/// What became of a submitted question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Submitted {
    /// It is its surface's open question. The host shows it now.
    Open,
    /// Its surface already has an open question; this one waits behind it
    /// and must not be shown yet.
    Queued,
}

/// What became of an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answered<P> {
    /// The open question was resolved. `next` is the question that took its
    /// place on the surface, if one was waiting.
    Resolved {
        resolution: Resolution,
        next: Option<Opened<P>>,
    },
    /// The question was resolved earlier. That resolution stands.
    AlreadyResolved,
    /// No such question was ever submitted here, or it is still waiting
    /// behind another and cannot be answered yet.
    Unknown,
    /// The choice is not one the question offered. The question stays open.
    UnknownChoice,
}

struct Open<P> {
    surface: String,
    choice_ids: Vec<String>,
    request: P,
}

struct Waiting<P> {
    id: String,
    choice_ids: Vec<String>,
    request: P,
}

/// The questions of every surface: the open one, those waiting behind it, and
/// the ids of all that have ended.
pub struct Asks<P> {
    open: HashMap<String, Open<P>>,
    open_by_surface: HashMap<String, String>,
    waiting: HashMap<String, VecDeque<Waiting<P>>>,
    /// Every id that has ended. Kept so a late answer is told apart from an
    /// unknown one. It only grows; questions are paced by people.
    resolved: HashSet<String>,
}

impl<P> Default for Asks<P> {
    fn default() -> Self {
        Asks {
            open: HashMap::new(),
            open_by_surface: HashMap::new(),
            waiting: HashMap::new(),
            resolved: HashSet::new(),
        }
    }
}

impl<P> Asks<P> {
    /// No questions.
    pub fn new() -> Self {
        Self::default()
    }

    /// Submit the question `id` for `surface`, offering `choice_ids`, with
    /// the host's own `request` to hold until it is shown. The host mints
    /// `id` and must never reuse one.
    pub fn submit(
        &mut self,
        id: &str,
        surface: &str,
        choice_ids: Vec<String>,
        request: P,
    ) -> Submitted {
        if self.open_by_surface.contains_key(surface) {
            self.waiting
                .entry(surface.to_string())
                .or_default()
                .push_back(Waiting {
                    id: id.to_string(),
                    choice_ids,
                    request,
                });
            Submitted::Queued
        } else {
            self.open_by_surface
                .insert(surface.to_string(), id.to_string());
            self.open.insert(
                id.to_string(),
                Open {
                    surface: surface.to_string(),
                    choice_ids,
                    request,
                },
            );
            Submitted::Open
        }
    }

    /// The request of the open question `id`, for a host that needs to
    /// change what it holds (and show it again).
    pub fn open_request_mut(&mut self, id: &str) -> Option<&mut P> {
        self.open.get_mut(id).map(|o| &mut o.request)
    }

    /// The request of every open question.
    pub fn open_requests_mut(&mut self) -> impl Iterator<Item = &mut P> {
        self.open.values_mut().map(|o| &mut o.request)
    }

    /// Whether `id` is an open question.
    pub fn is_open(&self, id: &str) -> bool {
        self.open.contains_key(id)
    }

    /// The surface the open question `id` was asked on.
    pub fn surface_of_open(&self, id: &str) -> Option<&str> {
        self.open.get(id).map(|o| o.surface.as_str())
    }

    /// The open question of `surface`, if it has one.
    pub fn open_id(&self, surface: &str) -> Option<&str> {
        self.open_by_surface.get(surface).map(String::as_str)
    }

    /// How many questions wait behind the open one of `surface`.
    pub fn waiting_count(&self, surface: &str) -> usize {
        self.waiting.get(surface).map(VecDeque::len).unwrap_or(0)
    }
}

impl<P: Clone> Asks<P> {
    /// Resolve an open question whatever its outcome, and open the next one
    /// waiting on its surface.
    fn resolve_open(&mut self, id: &str, outcome: Outcome) -> Answered<P> {
        let Some(open) = self.open.remove(id) else {
            return if self.resolved.contains(id) {
                Answered::AlreadyResolved
            } else {
                Answered::Unknown
            };
        };
        self.open_by_surface.remove(&open.surface);
        self.resolved.insert(id.to_string());
        let next = self.open_next(&open.surface);
        Answered::Resolved {
            resolution: Resolution {
                id: id.to_string(),
                surface: open.surface,
                outcome,
            },
            next,
        }
    }

    /// The person's answer to the open question `id`: a choice, or `None`
    /// for dismissed without choosing. A choice must be one the question
    /// offered, exactly.
    pub fn answer(&mut self, id: &str, choice: Option<&str>) -> Answered<P> {
        if let (Some(choice), Some(open)) = (choice, self.open.get(id)) {
            if !open.choice_ids.iter().any(|offered| offered == choice) {
                return Answered::UnknownChoice;
            }
        }
        let outcome = match choice {
            Some(choice) => Outcome::Answered(choice.to_string()),
            None => Outcome::Dismissed,
        };
        self.resolve_open(id, outcome)
    }

    /// The asker of the open question `id` stopped waiting. Nothing happens
    /// (`None`) if the question is not open: an answer may have arrived just
    /// before.
    pub fn time_out(&mut self, id: &str) -> Option<(Resolution, Option<Opened<P>>)> {
        match self.resolve_open(id, Outcome::TimedOut) {
            Answered::Resolved { resolution, next } => Some((resolution, next)),
            _ => None,
        }
    }

    /// Nobody is waiting for `id` any more, whether it is open or still
    /// waiting behind another: it ends as timed out. Withdrawing a waiting
    /// question opens nothing, since its surface's open question is still
    /// there. `None` if it has already ended or was never submitted.
    pub fn withdraw(&mut self, id: &str) -> Option<(Resolution, Option<Opened<P>>)> {
        if self.open.contains_key(id) {
            return self.time_out(id);
        }
        let (surface, at) = self.waiting.iter().find_map(|(surface, queue)| {
            queue
                .iter()
                .position(|w| w.id == id)
                .map(|at| (surface.clone(), at))
        })?;
        let queue = self.waiting.get_mut(&surface)?;
        queue.remove(at)?;
        if queue.is_empty() {
            self.waiting.remove(&surface);
        }
        self.resolved.insert(id.to_string());
        Some((
            Resolution {
                id: id.to_string(),
                surface,
                outcome: Outcome::TimedOut,
            },
            None,
        ))
    }

    /// `surface` went away. Its open question and every one waiting behind it
    /// end as cancelled, the open one first and the rest in the order they
    /// were asked. Nothing is opened.
    pub fn cancel_surface(&mut self, surface: &str) -> Vec<Resolution> {
        let mut out = Vec::new();
        if let Some(id) = self.open_by_surface.remove(surface) {
            if self.open.remove(&id).is_some() {
                self.resolved.insert(id.clone());
                out.push(Resolution {
                    id,
                    surface: surface.to_string(),
                    outcome: Outcome::Cancelled,
                });
            }
        }
        if let Some(queue) = self.waiting.remove(surface) {
            for waiting in queue {
                self.resolved.insert(waiting.id.clone());
                out.push(Resolution {
                    id: waiting.id,
                    surface: surface.to_string(),
                    outcome: Outcome::Cancelled,
                });
            }
        }
        out
    }
}

impl<P: Clone> Asks<P> {
    /// Make the next question waiting on `surface` its open one.
    fn open_next(&mut self, surface: &str) -> Option<Opened<P>> {
        let queue = self.waiting.get_mut(surface)?;
        let next = queue.pop_front()?;
        if queue.is_empty() {
            self.waiting.remove(surface);
        }
        self.open_by_surface
            .insert(surface.to_string(), next.id.clone());
        let opened = Opened {
            id: next.id.clone(),
            request: next.request.clone(),
        };
        self.open.insert(
            next.id,
            Open {
                surface: surface.to_string(),
                choice_ids: next.choice_ids,
                request: next.request,
            },
        );
        Some(opened)
    }
}

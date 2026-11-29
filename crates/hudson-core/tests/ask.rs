//! Questions put to a person, through the public API.

use hudson_core::ask::{Answered, Asks, Opened, Outcome, Resolution, Submitted};

fn choices() -> Vec<String> {
    vec!["yes".to_string(), "no".to_string()]
}

/// `Asks` with the request held as a plain label.
fn asks() -> Asks<&'static str> {
    Asks::new()
}

fn resolution(id: &str, surface: &str, outcome: Outcome) -> Resolution {
    Resolution {
        id: id.to_string(),
        surface: surface.to_string(),
        outcome,
    }
}

// ── one question at a time per surface ───────────────────────────────────────

#[test]
fn the_first_question_on_a_surface_is_open_at_once() {
    let mut asks = asks();
    assert_eq!(asks.submit("q1", "s", choices(), "first"), Submitted::Open);
    assert_eq!(asks.open_id("s"), Some("q1"));
    assert!(asks.is_open("q1"));
    assert_eq!(asks.surface_of_open("q1"), Some("s"));
}

#[test]
fn a_second_question_on_the_same_surface_waits() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    assert_eq!(
        asks.submit("q2", "s", choices(), "second"),
        Submitted::Queued
    );
    assert_eq!(asks.open_id("s"), Some("q1"));
    assert!(!asks.is_open("q2"));
    assert_eq!(asks.waiting_count("s"), 1);
}

#[test]
fn questions_on_different_surfaces_are_open_together() {
    let mut asks = asks();
    assert_eq!(asks.submit("q1", "a", choices(), "one"), Submitted::Open);
    assert_eq!(asks.submit("q2", "b", choices(), "two"), Submitted::Open);
}

#[test]
fn waiting_questions_open_in_the_order_they_were_asked() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    asks.submit("q2", "s", choices(), "second");
    asks.submit("q3", "s", choices(), "third");

    let Answered::Resolved { next, .. } = asks.answer("q1", Some("yes")) else {
        panic!("resolved");
    };
    assert_eq!(
        next,
        Some(Opened {
            id: "q2".to_string(),
            request: "second"
        })
    );
    let Answered::Resolved { next, .. } = asks.answer("q2", None) else {
        panic!("resolved");
    };
    assert_eq!(next.map(|o| o.id), Some("q3".to_string()));
    assert_eq!(asks.waiting_count("s"), 0);
}

// ── answered once ────────────────────────────────────────────────────────────

#[test]
fn an_answer_resolves_the_question_with_the_choice() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    assert_eq!(
        asks.answer("q1", Some("no")),
        Answered::Resolved {
            resolution: resolution("q1", "s", Outcome::Answered("no".to_string())),
            next: None,
        }
    );
    assert_eq!(asks.open_id("s"), None);
}

#[test]
fn dismissing_resolves_it_with_no_choice() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    let Answered::Resolved { resolution, .. } = asks.answer("q1", None) else {
        panic!("resolved");
    };
    assert_eq!(resolution.outcome, Outcome::Dismissed);
}

#[test]
fn a_second_answer_is_late_and_changes_nothing() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    asks.answer("q1", Some("yes"));
    assert_eq!(asks.answer("q1", Some("no")), Answered::AlreadyResolved);
    assert_eq!(asks.answer("q1", None), Answered::AlreadyResolved);
}

#[test]
fn an_answer_to_a_question_never_asked_is_unknown() {
    let mut asks = asks();
    assert_eq!(asks.answer("nope", Some("yes")), Answered::Unknown);
}

#[test]
fn a_question_still_waiting_cannot_be_answered() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    asks.submit("q2", "s", choices(), "second");
    assert_eq!(asks.answer("q2", Some("yes")), Answered::Unknown);
    assert_eq!(asks.waiting_count("s"), 1);
}

// ── only an offered choice is an answer ──────────────────────────────────────

#[test]
fn a_choice_the_question_did_not_offer_is_refused_and_it_stays_open() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    assert_eq!(
        asks.answer("q1", Some("do something else entirely")),
        Answered::UnknownChoice
    );
    assert_eq!(asks.answer("q1", Some("Yes")), Answered::UnknownChoice);
    assert!(asks.is_open("q1"));
    // The right answer still works afterwards.
    assert!(matches!(
        asks.answer("q1", Some("yes")),
        Answered::Resolved { .. }
    ));
}

#[test]
fn each_question_is_checked_against_its_own_choices() {
    let mut asks = asks();
    asks.submit("q1", "s", vec!["a".to_string()], "first");
    asks.submit("q2", "s", vec!["b".to_string()], "second");
    asks.answer("q1", Some("a"));
    assert_eq!(asks.answer("q2", Some("a")), Answered::UnknownChoice);
    assert!(matches!(
        asks.answer("q2", Some("b")),
        Answered::Resolved { .. }
    ));
}

// ── the asker stops waiting ──────────────────────────────────────────────────

#[test]
fn timing_out_the_open_question_resolves_it_and_opens_the_next() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    asks.submit("q2", "s", choices(), "second");
    let (ended, next) = asks.time_out("q1").expect("it was open");
    assert_eq!(ended, resolution("q1", "s", Outcome::TimedOut));
    assert_eq!(next.map(|o| o.id), Some("q2".to_string()));
}

#[test]
fn timing_out_after_the_answer_arrived_does_nothing() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    asks.answer("q1", Some("yes"));
    assert_eq!(asks.time_out("q1"), None);
}

#[test]
fn timing_out_leaves_a_waiting_question_alone() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    asks.submit("q2", "s", choices(), "second");
    assert_eq!(asks.time_out("q2"), None);
    assert_eq!(asks.waiting_count("s"), 1);
}

#[test]
fn withdrawing_a_waiting_question_ends_it_without_opening_anything() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    asks.submit("q2", "s", choices(), "second");
    asks.submit("q3", "s", choices(), "third");
    let (ended, next) = asks.withdraw("q2").expect("it was waiting");
    assert_eq!(ended, resolution("q2", "s", Outcome::TimedOut));
    assert_eq!(next, None);
    assert_eq!(asks.open_id("s"), Some("q1"));
    // It is gone from the line, and counted as ended.
    let Answered::Resolved { next, .. } = asks.answer("q1", Some("yes")) else {
        panic!("resolved");
    };
    assert_eq!(next.map(|o| o.id), Some("q3".to_string()));
    assert_eq!(asks.answer("q2", Some("yes")), Answered::AlreadyResolved);
}

#[test]
fn withdrawing_the_open_question_is_timing_it_out() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    asks.submit("q2", "s", choices(), "second");
    let (ended, next) = asks.withdraw("q1").expect("it was open");
    assert_eq!(ended.outcome, Outcome::TimedOut);
    assert_eq!(next.map(|o| o.id), Some("q2".to_string()));
    assert_eq!(asks.withdraw("q1"), None);
    assert_eq!(asks.withdraw("never"), None);
}

// ── the surface goes away ────────────────────────────────────────────────────

#[test]
fn a_surface_going_away_cancels_its_open_question_then_the_rest_in_order() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    asks.submit("q2", "s", choices(), "second");
    asks.submit("q3", "s", choices(), "third");
    asks.submit("other", "t", choices(), "elsewhere");
    assert_eq!(
        asks.cancel_surface("s"),
        [
            resolution("q1", "s", Outcome::Cancelled),
            resolution("q2", "s", Outcome::Cancelled),
            resolution("q3", "s", Outcome::Cancelled),
        ]
    );
    assert_eq!(asks.open_id("s"), None);
    assert_eq!(asks.waiting_count("s"), 0);
    assert_eq!(asks.answer("q2", Some("yes")), Answered::AlreadyResolved);
    // Another surface's question is untouched.
    assert!(asks.is_open("other"));
    assert!(asks.cancel_surface("s").is_empty());
}

#[test]
fn a_surface_can_be_asked_again_after_its_questions_were_cancelled() {
    let mut asks = asks();
    asks.submit("q1", "s", choices(), "first");
    asks.cancel_surface("s");
    assert_eq!(asks.submit("q2", "s", choices(), "again"), Submitted::Open);
}

// ── what the host holds ──────────────────────────────────────────────────────

#[test]
fn the_host_can_change_the_request_of_an_open_question() {
    let mut asks: Asks<String> = Asks::new();
    asks.submit("q1", "a", choices(), "one".to_string());
    asks.submit("q2", "b", choices(), "two".to_string());
    asks.submit("q3", "a", choices(), "three".to_string());
    for request in asks.open_requests_mut() {
        request.push('!');
    }
    *asks.open_request_mut("q1").unwrap() += "?";
    assert_eq!(
        asks.open_request_mut("q1").map(|r| r.clone()),
        Some("one!?".to_string())
    );
    assert_eq!(asks.open_request_mut("q3"), None);
    // A waiting question keeps the request it was submitted with.
    let Answered::Resolved { next, .. } = asks.answer("q1", None) else {
        panic!("resolved");
    };
    assert_eq!(next.map(|o| o.request), Some("three".to_string()));
}

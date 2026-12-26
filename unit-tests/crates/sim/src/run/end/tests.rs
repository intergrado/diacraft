use std::num::NonZeroU32;

use crate::limits::{MAX_EVENTS, MAX_TOKENS};
use crate::run::slots::Place;
use crate::test_support::{Draft, minutes};
use crate::{Ended, Gateway, Kind, Level, Limit, NodeId, Run, Span, Ticks, TimeUnit, Trigger};

/// A run of `Order received`, `Check` of ten minutes and `Done` after two events: its token is at work.
fn at_work(duration: Option<f64>) -> (Run, Place, NodeId) {
    let (mut draft, _, check, _) = Draft::sound();
    draft.data(check).time = Some(minutes(10.0));
    draft.scenario.duration = duration.map(|value| Span { value, unit: TimeUnit::Minute });
    let mut run = Run::new(draft.model, draft.scenario, Level::Time).unwrap();
    assert_eq!(run.step(2).events, 2);
    (run, Place(NonZeroU32::MIN), check)
}

/// Its token has gone on, so it is not counted, and the run is no longer by it.
#[test]
fn what_was_made_for_a_visit_that_is_over_does_not_move_the_clock() {
    let (mut run, token, check) = at_work(None);
    run.state.end_after(token, Ticks::of(500.0, TimeUnit::Minute));
    let progress = run.step(100);
    assert_eq!((progress.ended, progress.at, progress.events), (Some(Ended::Done), Ticks(600_000_000), 4));
    assert_eq!(run.counts(check).completed, 1);
}

/// The work would end at 10, so the step that began it says that the run is over.
#[test]
fn a_run_with_a_duration_ends_there_though_a_later_event_is_left() {
    let (run, ..) = at_work(Some(9.0));
    let progress = run.progress();
    assert_eq!((progress.ended, progress.at, progress.events), (Some(Ended::Duration), Ticks(540_000_000), 2));
    assert!(!run.state.end.ran_empty());
}

/// The last event that fits is done, and the next one is not.
#[test]
fn a_run_ends_before_the_event_that_is_one_too_many() {
    let (mut run, ..) = at_work(None);
    run.state.events = MAX_EVENTS - 1;
    let progress = run.step(100);
    assert_eq!((progress.ended, progress.events, progress.at), (Some(Ended::Limit(Limit::Events)), MAX_EVENTS, Ticks(600_000_000)));
    // Exactly as many as fit are no limit.
    let (mut run, ..) = at_work(None);
    run.state.events = MAX_EVENTS - 2;
    assert_eq!(run.step(100).ended, Some(Ended::Done));
}

/// The ways before the token that is one too many are gone, and the others are not.
#[test]
fn a_split_at_the_limit_of_tokens_makes_those_that_fit() {
    let mut draft = Draft::new();
    let (start, split, end) = (draft.start("Start", 1), draft.node("P", Kind::Gateway(Gateway::Parallel)), draft.node("E", Kind::End(Trigger::None)));
    draft.flow(start, split);
    for _ in 0..4 {
        draft.flow(split, end);
    }
    let mut run = Run::new(draft.model, draft.scenario, Level::Time).unwrap();
    run.step(1);
    run.state.made = MAX_TOKENS - 2;
    let progress = run.step(100);
    assert_eq!((progress.ended, progress.events), (Some(Ended::Limit(Limit::Tokens)), 2));
    assert_eq!(run.results().flows, [1, 1, 1, 1, 0]);
    assert_eq!(run.results().notes.len(), 2);
}

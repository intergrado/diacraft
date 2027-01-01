use crate::limits::MAX_FLOWS;
use crate::tally::steps_of;
use crate::test_support::{Draft, minutes, task};
use crate::{Ended, Gateway, Kind, Level, Run, Span, TimeUnit, Trigger};

/// The steps of a whole run of `draft`, made before the count begins, and the tokens that came to its last element, the join.
fn work(draft: &Draft) -> (u64, u64) {
    let mut run = Run::new(draft.model.clone(), draft.scenario.clone(), Level::Time).unwrap();
    let steps = steps_of(|| while run.step(1_000_000).ended.is_none() {});
    assert!(matches!(run.progress().ended, Some(Ended::Done | Ended::Duration)));
    (steps, run.results().nodes.last().unwrap().started)
}

/// Asserts that twice the tokens take twice the steps, and each token a few.
fn grows_with_the_tokens(one: (u64, u64), two: (u64, u64)) {
    assert!(one.0 <= 30 * one.1 && two.0 <= 30 * two.1, "{one:?} {two:?}");
    assert!(two.0 * 10 <= one.0 * 21, "{one:?} {two:?}");
}

#[test]
fn a_join_of_8000_flows_takes_steps_by_its_tokens() {
    let joined = |arrivals: u32| {
        let mut draft = Draft::new();
        let (start, join) = (draft.start("Start", arrivals), draft.node("J", Kind::Gateway(Gateway::Parallel)));
        for _ in 0..MAX_FLOWS {
            draft.flow(start, join);
        }
        work(&draft)
    };
    let (two, four) = (joined(2), joined(4));
    assert_eq!((two.1, four.1), (16_000, 32_000));
    grows_with_the_tokens(two, four);
}

/// Each minute one more token of the same instance comes to the join, and the other branch never does.
#[test]
fn a_hundred_thousand_waiting_tokens_take_steps_by_their_number() {
    let waiting = |tokens: u32| {
        let mut draft = Draft::new();
        let (start, a) = (draft.start("Start", 1), draft.node("A", task()));
        let (split, never) = (draft.node("P", Kind::Gateway(Gateway::Parallel)), draft.node("Never", Kind::Throw(Trigger::None)));
        let join = draft.node("J", Kind::Gateway(Gateway::Parallel));
        for (from, to) in [(start, a), (a, split), (split, a), (split, join), (never, join)] {
            draft.flow(from, to);
        }
        draft.data(a).time = Some(minutes(1.0));
        draft.scenario.duration = Some(Span { value: f64::from(tokens), unit: TimeUnit::Minute });
        work(&draft)
    };
    let (half, whole) = (waiting(50_000), waiting(100_000));
    assert_eq!((half.1, whole.1), (50_000, 100_000));
    grows_with_the_tokens(half, whole);
}

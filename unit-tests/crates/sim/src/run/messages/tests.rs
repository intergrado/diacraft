use std::num::NonZeroU32;

use crate::limits::MAX_MESSAGES;
use crate::run::slots::Place;
use crate::run::token::Doing;
use crate::test_support::{Draft, minutes};
use crate::{Activity, Ended, Gateway, How, Kind, Level, NodeId, Run, Ticks, TimeUnit, Trigger};

/// The token at `node`.
fn token_at(run: &Run, node: NodeId) -> Place {
    let is_there = |place: &Place| run.state.live.token(*place).is_some_and(|token| token.node == node);
    (1..100).map(|at| Place(NonZeroU32::new(at).unwrap())).find(is_there).unwrap()
}

/// The message comes at 4, and the clerk is free at 12. The token waited 8 minutes for the clerk and not 12.
#[test]
fn a_receive_task_asks_for_its_resources_when_its_message_is_there() {
    let mut draft = Draft::new();
    let (start, split) = (draft.start("Start", 1), draft.node("P", Kind::Gateway(Gateway::Parallel)));
    let work = || Kind::Activity(Activity { receives: false, repeats: false });
    let answer = draft.node("Answer", Kind::Activity(Activity { receives: true, repeats: false }));
    let (slow, busy, tell) = (draft.node("Slow", work()), draft.node("Busy", work()), draft.node("Tell", Kind::Throw(Trigger::Message)));
    for (from, to) in [(start, split), (split, answer), (split, slow), (split, busy), (slow, tell)] {
        draft.flow(from, to);
    }
    draft.data(slow).time = Some(minutes(4.0));
    draft.data(busy).time = Some(minutes(12.0));
    draft.message(tell, answer);
    let clerk = draft.resource("Clerk", 1);
    draft.needs(answer, How::All, &[(clerk, 1)]);
    draft.needs(busy, How::All, &[(clerk, 1)]);
    let mut run = Run::new(draft.model, draft.scenario, Level::Resources).unwrap();
    while run.progress().at < Ticks::of(4.0, TimeUnit::Minute) {
        run.step(1);
    }
    let token = token_at(&run, answer);
    assert!(matches!(run.state.live.token(token).unwrap().doing, Doing::Receives { .. }));
    run.step(2);
    assert_eq!(run.state.live.token(token).unwrap().doing, Doing::Asks { takes: Ticks::ZERO });
    assert_eq!(run.state.live.stay(token).and_then(|stay| stay.asked()), Some(Ticks::of(4.0, TimeUnit::Minute)));
    assert_eq!(run.step(100).ended, Some(Ended::Done));
    assert_eq!((run.progress().at, run.counts(answer).completed), (Ticks::of(12.0, TimeUnit::Minute), 1));
}

/// Each message is an event, also one to an element that waits for none.
#[test]
fn every_message_counts_as_an_event() {
    let events = |messages: usize| {
        let (mut draft, start, check, _) = Draft::sound();
        for _ in 0..messages {
            draft.message(start, check);
        }
        let mut run = Run::new(draft.model, draft.scenario, Level::Time).unwrap();
        assert_eq!(run.step(1_000_000).ended, Some(Ended::Done));
        run.progress().events
    };
    let without = events(0);
    assert_eq!((events(1), events(MAX_MESSAGES)), (without + 1, without + MAX_MESSAGES as u64));
}

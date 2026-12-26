use super::{Edge, Edges};
use crate::graph::Graph;
use crate::run::plan::Plan;
use crate::test_support::{Draft, minutes, sub_process};
use crate::{Ended, Kind, Level, NodeId, Run, Trigger};

fn on(on: NodeId, trigger: Trigger, interrupts: bool) -> Kind {
    Kind::Boundary { on, trigger, interrupts }
}

fn edges(draft: &Draft, level: Level) -> Edges {
    let graph = Graph::new(&draft.model).unwrap();
    Plan::new(draft.model.clone(), draft.scenario.clone(), graph, level).edges
}

/// The first of a sender, a time and a probability that an event has is what makes it happen. The first level reads no time.
#[test]
fn an_event_goes_by_its_sender_then_its_time_then_its_probability() {
    let mut draft = Draft::new();
    let sub = draft.node("Sub", sub_process());
    let tell = draft.inside(sub, "Tell", Kind::End(Trigger::Message));
    draft.inside(sub, "Failed", Kind::End(Trigger::Error));
    let kinds = [
        (Trigger::Message, true),
        (Trigger::Timer, true),
        (Trigger::Other, false),
        (Trigger::Error, true),
        (Trigger::Error, true),
        (Trigger::Other, true),
        (Trigger::Other, false),
        (Trigger::Other, true),
        (Trigger::Other, true),
    ];
    let [asked, timer, both, first, second, half, beside, rest, never] =
        kinds.map(|(trigger, interrupts)| draft.node("Edge", on(sub, trigger, interrupts)));
    draft.message(tell, asked);
    for event in [asked, timer, both, first, second] {
        draft.data(event).time = Some(minutes(1.0));
    }
    for (event, share) in [(asked, 0.5), (both, 0.125), (first, 0.5), (second, 0.5), (half, 0.5), (beside, 0.75), (rest, 0.25)] {
        draft.data(event).probability = Some(share);
    }
    let later = Edge {
        hears: true,
        error: Some(first),
        timed: vec![(timer, true), (both, false)],
        interrupting: vec![(half, 0.5), (rest, 0.75)],
        beside: vec![(beside, 0.75)],
    };
    for level in [Level::Time, Level::Resources] {
        let edges = edges(&draft, level);
        assert_eq!((edges.0.keys().copied().collect::<Vec<_>>(), &edges.0[&sub]), (vec![sub], &later));
        assert_eq!((edges.error_on(sub), edges.error_on(never)), (Some(first), None));
    }
    let before = Edge { timed: vec![], beside: vec![(both, 0.125), (beside, 0.75)], ..later };
    assert_eq!(edges(&draft, Level::Validation).0[&sub], before);
}

/// A run of ten tokens through `Check` of one minute, which has a timer for each of `times` on its edge. How many events it took.
fn with_timers(times: impl Iterator<Item = (f64, bool)>) -> u64 {
    let (mut draft, start, check, _) = Draft::sound();
    draft.data(start).arrivals = Some(10);
    for (time, interrupts) in times {
        let event = draft.node("Edge", on(check, Trigger::Timer, interrupts));
        draft.data(event).time = Some(minutes(time));
    }
    let mut run = Run::new(draft.model, draft.scenario, Level::Time).unwrap();
    assert_eq!(run.step(1_000_000).ended, Some(Ended::Done));
    assert_eq!(run.counts(check).completed, 10);
    run.progress().events
}

/// Each deadline that a token keeps beside its next one counts towards the limit of events, so that a model of thousands of timers and a million
/// tokens ends there and not at the end of the memory. What stands behind one that interrupts is not kept.
#[test]
fn deadlines_that_a_token_keeps_count_as_events() {
    let without = with_timers([].into_iter());
    assert_eq!(with_timers([(5.0, true)].into_iter()), without);
    assert_eq!(with_timers((0..1_000).map(|at| (5.0 + f64::from(at), false))), without + 10 * 999);
    assert_eq!(with_timers((0..1_000).map(|at| (5.0 + f64::from(at), at == 3))), without + 10 * 3);
}

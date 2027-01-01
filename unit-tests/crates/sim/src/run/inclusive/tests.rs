use super::{Inclusive, Spot, settle};
use crate::run::joins;
use crate::run::slots::Place;
use crate::run::token::Doing;
use crate::test_support::{Draft, task};
use crate::{Counts, FlowId, Gateway, Kind, Level, NodeId, ProcessId, Run, Ticks, Trigger};

/// A run of a process in which A and B lead to an inclusive join and that to End, before its first event. Gives A, the join and the flow from B to
/// it.
fn joined() -> (Run, NodeId, NodeId, FlowId) {
    let mut draft = Draft::new();
    let start = draft.start("Start", 1);
    let [a, b] = ["A", "B"].map(|name| draft.node(name, task()));
    let (join, end) = (draft.node("Any", Kind::Gateway(Gateway::Inclusive)), draft.node("End", Kind::End(Trigger::None)));
    draft.flow(start, a);
    draft.flow(a, join);
    let from_b = draft.flow(b, join);
    draft.flow(join, end);
    (Run::new(draft.model, draft.scenario, Level::Time).unwrap(), a, join, from_b)
}

/// Makes a token in `scope` that works at `node`.
fn at_work(run: &mut Run, scope: Place, node: NodeId) -> Place {
    let token = run.state.make(scope, node).unwrap();
    run.state.does(token, Doing::Works);
    token
}

/// Brings a token of `scope` to `join` by `flow`.
fn at_join(run: &mut Run, scope: Place, join: NodeId, flow: FlowId) {
    let token = run.state.make(scope, join).unwrap();
    run.state.puts(token, join, Some(flow));
    run.state.comes(token);
    joins::comes(&run.plan, &mut run.state, token, flow);
}

/// The tokens looked at while the joins are asked.
fn looked(run: &mut Run) -> u64 {
    let before = run.state.events;
    settle(&run.plan, &mut run.state);
    run.state.events - before
}

/// Ten thousand tokens at one element are one place to look at, and as long as one of them is there the join is not asked again.
#[test]
fn a_join_is_asked_again_when_the_last_token_that_holds_it_has_left() {
    let (mut run, a, join, from_b) = joined();
    let scope = run.state.live.begin(ProcessId(0), 0, Ticks::ZERO, None).unwrap();
    let tokens: Vec<_> = (0..10_000).map(|_| at_work(&mut run, scope, a)).collect();
    at_join(&mut run, scope, join, from_b);
    assert_eq!((looked(&mut run), looked(&mut run)), (1, 0));
    for token in &tokens[1..] {
        run.state.ends(*token);
        assert_eq!(looked(&mut run), 0);
    }
    // A second token on the filled flow changes nothing.
    at_join(&mut run, scope, join, from_b);
    assert_eq!((looked(&mut run), run.counts(join)), (0, Counts { started: 2, completed: 0, waiting: 2 }));
    run.state.ends(tokens[0]);
    // The join goes on, is asked for the other token and goes on again. The first token is on its way behind the join then.
    assert_eq!((looked(&mut run), run.counts(join)), (3, Counts { started: 2, completed: 2, waiting: 0 }));
    assert!(run.state.inclusive.held.is_empty() && run.state.inclusive.holds.is_empty() && run.state.inclusive.asked.is_empty());
}

/// Tokens of another instance do not matter, and those of an instance that has ended leave nothing behind.
#[test]
fn a_join_belongs_to_one_instance() {
    let (mut run, a, join, from_b) = joined();
    let [one, other] = [(); 2].map(|()| run.state.live.begin(ProcessId(0), 0, Ticks::ZERO, None).unwrap());
    let holder = at_work(&mut run, one, a);
    at_join(&mut run, one, join, from_b);
    at_join(&mut run, other, join, from_b);
    looked(&mut run);
    assert_eq!(run.counts(join), Counts { started: 2, completed: 1, waiting: 1 });
    assert_eq!(run.state.inclusive.held.values().collect::<Vec<_>>(), [&Spot::Node(a)]);
    let number = run.state.live.scope(one).unwrap().number;
    run.state.inclusive.forget(number);
    run.state.ends(holder);
    assert_eq!((looked(&mut run), run.state.inclusive.held.len(), run.state.inclusive.holds.len()), (0, 0, 0));
}

/// Nothing is kept for the tokens of a process without an inclusive join.
#[test]
fn only_processes_with_an_inclusive_join_are_watched() {
    let (run, a, ..) = joined();
    assert!(run.state.inclusive.watches(a) && !run.state.inclusive.watches(NodeId(99)));
    let (draft, start, check, _) = Draft::sound();
    let mut run = Run::new(draft.model, draft.scenario, Level::Time).unwrap();
    assert!(!run.state.inclusive.watches(start) && !run.state.inclusive.watches(check));
    let empty: Inclusive = run.state.inclusive.clone();
    run.step(2);
    assert_eq!(run.state.inclusive, empty);
}

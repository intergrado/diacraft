use crate::tally::steps_of;
use crate::test_support::{Draft, minutes, sub_process, task};
use crate::{Counts, Gateway, Kind, Level, Run, Ticks, TimeUnit, Trigger};

/// The instance that ends has a few tokens, one of them in a sub-process, and `others` have one each.
fn steps_of_an_end(others: u32) -> u64 {
    let mut draft = Draft::new();
    let (start, long) = (draft.start("Start", others), draft.node("Long", task()));
    let (kill, split) = (draft.start("Kill", 1), draft.node("P", Kind::Gateway(Gateway::Parallel)));
    let (wait, sub, stop) = (draft.node("Wait", task()), draft.node("Sub", sub_process()), draft.node("T", Kind::End(Trigger::Terminate)));
    let inside = [(); 3].map(|()| draft.inside(sub, "Inside", task()));
    for (from, to) in [(start, long), (kill, split), (split, wait), (split, sub), (split, long), (wait, stop)] {
        draft.flow(from, to);
    }
    for node in inside.into_iter().chain([long]) {
        draft.data(node).time = Some(minutes(100.0));
    }
    draft.data(wait).time = Some(minutes(10.0));
    let mut run = Run::new(draft.model, draft.scenario, Level::Time).unwrap();
    while run.progress().at < Ticks::of(10.0, TimeUnit::Minute) {
        run.step(1);
    }
    let steps = steps_of(|| assert_eq!(run.step(1).ended, None));
    assert_eq!(inside.map(|node| run.counts(node)), [Counts { started: 1, completed: 0, waiting: 0 }; 3]);
    assert_eq!((run.counts(stop).completed, run.counts(long).completed, run.progress().completed), (1, 0, 1));
    assert_eq!(run.state.live.tokens().count(), others as usize);
    steps
}

#[test]
fn to_end_an_instance_costs_what_it_holds_and_not_what_the_run_holds() {
    let (few, many) = (steps_of_an_end(10), steps_of_an_end(10_000));
    assert!(few == many && few < 100, "{few} {many}");
}

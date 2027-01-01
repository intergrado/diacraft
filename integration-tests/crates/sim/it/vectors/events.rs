//! The vectors of events on edges and of ends that take more than their own token.

use diacraft_sim::{How, Kind, Level, NodeId, ResourceId, Trigger};

use super::{all, figures, times, waits};
use crate::models::{Draft, begin, counts, finish, length, minutes, notes, parallel, process, signal, sub_process, times_on, units};

/// A row of the table of V27: the event, its time and its probability, and then A completed, the tokens of T, the length and the clerk's busy time.
struct Row(Trigger, bool, Option<f64>, Option<f64>, u64, u64, f64, u128);

#[test]
fn v19_a_terminate_end_event_ends_its_sub_process_and_the_token_goes_on() {
    let mut draft = Draft::new();
    let (start, sub, end) = (draft.start("Start", 2), draft.node("Sub", sub_process()), draft.node("End", finish()));
    draft.data(start).interval = Some(minutes(5.0));
    draft.chain(&[start, sub, end]);
    let (inner, p) = (draft.inside(sub, "S", begin()), draft.inside(sub, "P", parallel()));
    let (a, stop) = (draft.task_inside(sub, "A", 10.0), draft.inside(sub, "Stop", Kind::End(Trigger::Terminate)));
    let (b, done) = (draft.task_inside(sub, "B", 30.0), draft.inside(sub, "E", finish()));
    draft.chain(&[inner, p, a, stop]);
    draft.chain(&[p, b, done]);
    let results = draft.results(Level::Time);
    assert_eq!(all(&results, [sub, a, b, end]), [(2, 2), (2, 2), (2, 0), (2, 2)]);
    assert_eq!((times(&results, sub), length(&results), notes(&results)), ((2, 10.0, 10.0, 10.0, 20.0), 15.0, vec![]));
}

#[test]
fn v20_a_terminate_end_event_at_the_top_completes_its_instance() {
    let mut draft = Draft::new();
    let (start, p) = (draft.start("Start", 1), draft.node("P", parallel()));
    let (a, b, c) = (draft.task("A", 10.0), draft.task("B", 30.0), draft.task("C", 5.0));
    let (t, join, end) = (draft.node("T", Kind::End(Trigger::Terminate)), draft.node("J", parallel()), draft.node("End", finish()));
    draft.chain(&[start, p, a, t]);
    draft.chain(&[p, b, join]);
    draft.chain(&[p, c, join, end]);
    let results = draft.results(Level::Time);
    assert_eq!(all(&results, [b, join, t, end]), [(1, 0), (1, 0), (1, 1), (0, 0)]);
    assert_eq!((length(&results), process(&results, 0).1, notes(&results)), (10.0, 1, vec![]));
    assert_eq!(figures(&results.processes[0].time), (1, 10.0, 10.0, 10.0, 10.0));
}

/// The process of the vectors: Start → A 30 → End, where A needs the one clerk.
fn work_of_30(arrivals: u32) -> (Draft, NodeId, NodeId, ResourceId) {
    let mut draft = Draft::new();
    let (start, a, end) = (draft.start("Start", arrivals), draft.task("A", 30.0), draft.node("End", finish()));
    draft.chain(&[start, a, end]);
    let clerk = draft.resource("Clerk", 1);
    draft.needs(a, How::All, &[(clerk, 1)]);
    (draft, a, end, clerk)
}

#[test]
fn v26_a_deadline_counts_from_the_coming_also_while_a_token_waits_for_its_clerk() {
    let (mut draft, a, end, clerk) = work_of_30(2);
    draft.data(NodeId(0)).interval = Some(minutes(5.0));
    let (timer, t) = draft.edge(a, Trigger::Timer, true);
    draft.data(timer).time = Some(minutes(20.0));
    let out = draft.last_flow();
    let (results, moves) = draft.played();
    assert_eq!(all(&results, [a, t, end]), [(2, 0), (2, 2), (0, 0)]);
    assert_eq!((waits(&results, a).1, waits(&results, a).2, times_on(&moves, out)), (0.0, 15.0, vec![20.0, 25.0]));
    assert_eq!((units(&results, clerk), length(&results)), ((2, 25, 25), 25.0));
    assert_eq!(figures(&results.processes[0].time), (2, 20.0, 20.0, 20.0, 40.0));
}

#[test]
fn v27_an_event_on_an_edge_happens_by_its_time_or_its_probability() {
    let rows = [
        Row(Trigger::Timer, true, Some(20.0), None, 0, 1, 20.0, 20),
        Row(Trigger::Timer, false, Some(20.0), None, 1, 1, 30.0, 30),
        Row(Trigger::Timer, true, Some(30.0), None, 1, 0, 30.0, 30),
        Row(Trigger::Timer, false, Some(40.0), None, 1, 0, 30.0, 30),
        Row(Trigger::Other, true, Some(20.0), None, 0, 1, 20.0, 20),
        Row(Trigger::Error, true, None, Some(1.0), 0, 1, 30.0, 30),
        Row(Trigger::Other, false, None, Some(1.0), 1, 1, 30.0, 30),
        Row(Trigger::Other, true, None, None, 1, 0, 30.0, 30),
    ];
    for Row(trigger, interrupts, time, probability, completed, happened, ends, busy) in rows {
        let (mut draft, a, end, clerk) = work_of_30(1);
        let (event, t) = draft.edge(a, trigger.clone(), interrupts);
        draft.data(event).time = time.map(minutes);
        draft.data(event).probability = probability;
        let results = draft.results(Level::Resources);
        let which = format!("{trigger:?} {interrupts} {time:?} {probability:?}");
        assert_eq!((counts(&results, a).1, counts(&results, t).0, length(&results)), (completed, happened, ends), "{which}");
        assert_eq!((units(&results, clerk).1, counts(&results, end).0), (busy, completed), "{which}");
    }
}

#[test]
fn v28_a_deadline_on_a_sub_process_ends_all_that_lives_inside() {
    let mut draft = Draft::new();
    let (start, sub, end) = (draft.start("Start", 1), draft.node("Sub", sub_process()), draft.node("End", finish()));
    draft.chain(&[start, sub, end]);
    let (timer, t) = draft.edge(sub, Trigger::Timer, true);
    draft.data(timer).time = Some(minutes(20.0));
    let (inner, p) = (draft.inside(sub, "S", begin()), draft.inside(sub, "P", parallel()));
    let [a, b, c] = [("A", 10.0), ("B", 30.0), ("C", 40.0)].map(|(name, time)| draft.task_inside(sub, name, time));
    let (join, done) = (draft.inside(sub, "J", parallel()), draft.inside(sub, "E", finish()));
    draft.chain(&[inner, p]);
    for task in [a, b, c] {
        draft.chain(&[p, task, join]);
    }
    draft.chain(&[join, done]);
    let clerk = draft.resource("Clerk", 1);
    draft.scenario.resources[0].fixed_cost = 7.0;
    draft.needs(b, How::All, &[(clerk, 1)]);
    draft.needs(c, How::All, &[(clerk, 1)]);
    let results = draft.results(Level::Resources);
    assert_eq!(all(&results, [sub, a, b, c, join, t, end]), [(1, 0), (1, 1), (1, 0), (1, 0), (1, 0), (1, 1), (0, 0)]);
    assert_eq!((waits(&results, b), waits(&results, c).0), ((1, 0.0, 0.0, 0.0, 0.0), 0));
    assert_eq!((units(&results, clerk), results.resources[0].fixed_cost, length(&results)), ((1, 20, 20), 7.0, 20.0));
    assert_eq!(notes(&results), Vec::<&str>::new());

    // Those that wait leave the queue before those at work give back, the last to ask first.
    let mut draft = Draft::new();
    let (start, sub) = (draft.start("Start", 1), draft.node("Sub", sub_process()));
    draft.flow(start, sub);
    let (timer, _) = draft.edge(sub, Trigger::Timer, true);
    draft.data(timer).time = Some(minutes(10.0));
    let p = draft.inside(sub, "P", parallel());
    let clerk = draft.resource("Clerk", 2);
    for (name, time, quantity) in [("X", 30.0, 1), ("Y", 5.0, 2), ("Z", 5.0, 1)] {
        let task = draft.task_inside(sub, name, time);
        draft.flow(p, task);
        draft.needs(task, How::All, &[(clerk, quantity)]);
    }
    let results = draft.results(Level::Resources);
    assert_eq!((length(&results), units(&results, clerk)), (10.0, (1, 10, 20)));
}

/// The process of the vector V32: In stands in Out, and the error end event in In. Gives Out, In, B, the error end, the end at the top and the end
/// that the event on Out leads to.
fn failing(with_event: bool) -> (Draft, [NodeId; 5], Option<NodeId>) {
    let mut draft = Draft::new();
    let (start, out, end) = (draft.start("Start", 1), draft.node("Out", sub_process()), draft.node("End", finish()));
    draft.chain(&[start, out, end]);
    let after = with_event.then(|| draft.edge(out, Trigger::Error, true).1);
    let (begins, inner, done) = (draft.inside(out, "S", begin()), draft.inside(out, "In", sub_process()), draft.inside(out, "E", finish()));
    draft.chain(&[begins, inner, done]);
    let (first, p, a) = (draft.inside(inner, "S", begin()), draft.inside(inner, "P", parallel()), draft.task_inside(inner, "A", 10.0));
    let (error, b) = (draft.inside(inner, "Failed", Kind::End(Trigger::Error)), draft.task_inside(inner, "B", 30.0));
    let last = draft.inside(inner, "E", finish());
    draft.chain(&[first, p, a, error]);
    draft.chain(&[p, b, last]);
    (draft, [out, inner, b, error, end], after)
}

#[test]
fn v32_an_error_goes_outward_to_the_sub_process_that_takes_it() {
    for with_event in [true, false] {
        let (draft, [out, inner, b, _, end], after) = failing(with_event);
        let results = draft.results(Level::Time);
        assert_eq!(all(&results, [out, inner, b, end]), [(1, 0), (1, 0), (1, 0), (0, 0)], "{with_event}");
        assert_eq!(after.map(|t| counts(&results, t)), with_event.then_some((1, 1)));
        assert_eq!(figures(&results.processes[0].time), (1, 10.0, 10.0, 10.0, 10.0), "{with_event}");
        // Without the event no token has reached an end event at the top.
        assert_eq!((process(&results, 0), length(&results)), ((1, 1, u64::from(with_event)), 10.0), "{with_event}");
    }
}

#[test]
fn v38_a_signal_is_heard_only_while_the_activity_has_a_token() {
    for (c_takes, a_counts, end_counts, t_counts, ends) in [(2.0, (1, 1), 1, 0, 15.0), (8.0, (1, 0), 0, 1, 8.0)] {
        let mut draft = Draft::new();
        let (start, p) = (draft.start("Start", 1), draft.node("P", parallel()));
        let (c, stop, e1) = (draft.task("C", c_takes), draft.node("Stop", Kind::Throw(signal("Stop"))), draft.node("E1", finish()));
        let (d, a, end) = (draft.task("D", 5.0), draft.task("A", 10.0), draft.node("End", finish()));
        draft.chain(&[start, p, c, stop, e1]);
        draft.chain(&[p, d, a, end]);
        let (_, t) = draft.edge(a, signal("Stop"), true);
        let results = draft.results(Level::Time);
        assert_eq!((counts(&results, a), counts(&results, end).0, counts(&results, t).0, length(&results)), (a_counts, end_counts, t_counts, ends));
    }
}

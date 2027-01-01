//! Events on the edge of an activity, terminate end events and errors. A test that names a vector holds what
//! says of it, its times by the moves along the flows.

use diacraft_sim::{Counts, How, Kind, Level, NodeId, ResourceId, Results, Run, Trigger};

use crate::models::{
    Draft, begin, counts, exclusive, finish, length, minutes, notes, parallel, process, receive, signal, sub_process, times_on, units,
};

/// Start → A 30 → End, where A needs the one clerk. Gives A, End and the clerk.
fn work_of_30(arrivals: u32) -> (Draft, NodeId, NodeId, ResourceId) {
    let mut draft = Draft::new();
    let (start, a, end) = (draft.start("Start", arrivals), draft.task("A", 30.0), draft.node("End", finish()));
    draft.chain(&[start, a, end]);
    let clerk = draft.resource("Clerk", 1);
    draft.needs(a, How::All, &[(clerk, 1)]);
    (draft, a, end, clerk)
}

fn all<const N: usize>(results: &Results, nodes: [NodeId; N]) -> [(u64, u64); N] {
    nodes.map(|node| counts(results, node))
}

#[test]
fn a_deadline_counts_from_the_coming_and_also_while_a_token_waits_for_its_clerk() {
    let (mut draft, a, end, clerk) = work_of_30(2);
    draft.data(NodeId(0)).interval = Some(minutes(5.0));
    let (timer, late) = draft.edge(a, Trigger::Timer, true);
    draft.data(timer).time = Some(minutes(20.0));
    let out = draft.last_flow();
    let (results, moves) = draft.played();
    assert_eq!(all(&results, [a, timer, late, end]), [(2, 0), (2, 2), (2, 2), (0, 0)]);
    assert_eq!(times_on(&moves, out), [20.0, 25.0]);
    assert_eq!((units(&results, clerk), length(&results)), ((2, 25, 25), 25.0));
    assert_eq!((process(&results, 0), notes(&results)), ((2, 2, 2), vec![]));
}

/// The trigger of the event, whether it interrupts, its time and its probability; then A completed, T, the length and the clerk's time.
#[test]
fn an_event_on_an_edge_happens_by_its_time_or_its_probability_whatever_its_trigger() {
    type Row = (Trigger, bool, Option<f64>, Option<f64>, (u64, u64, f64));
    let rows: [Row; 8] = [
        (Trigger::Timer, true, Some(20.0), None, (0, 1, 20.0)),
        (Trigger::Timer, false, Some(20.0), None, (1, 1, 30.0)),
        (Trigger::Timer, true, Some(30.0), None, (1, 0, 30.0)),
        (Trigger::Timer, false, Some(40.0), None, (1, 0, 30.0)),
        (Trigger::Other, true, Some(20.0), None, (0, 1, 20.0)),
        (Trigger::Error, true, None, Some(1.0), (0, 1, 30.0)),
        (Trigger::Other, false, None, Some(1.0), (1, 1, 30.0)),
        (Trigger::Other, true, None, None, (1, 0, 30.0)),
    ];
    for (trigger, interrupts, time, probability, (completed, happened, ends)) in rows {
        let (mut draft, a, end, clerk) = work_of_30(1);
        let (event, after) = draft.edge(a, trigger.clone(), interrupts);
        draft.data(event).time = time.map(minutes);
        draft.data(event).probability = probability;
        let (results, _) = draft.played();
        let wanted = [(1, completed), (completed, completed), (happened, happened), (happened, happened)];
        assert_eq!(all(&results, [a, end, event, after]), wanted, "{trigger:?} {interrupts} {time:?}");
        assert_eq!(length(&results), ends, "{trigger:?} {interrupts} {time:?}");
        let busy = units(&results, clerk);
        assert_eq!((busy.0, busy.1), (1, if ends > 20.0 { 30 } else { 20 }), "{trigger:?} {interrupts} {time:?}");
    }
}

#[test]
fn a_deadline_on_a_sub_process_ends_all_that_lives_inside() {
    let mut draft = Draft::new();
    let (start, sub, end) = (draft.start("Start", 1), draft.node("Sub", sub_process()), draft.node("End", finish()));
    draft.chain(&[start, sub, end]);
    let (timer, late) = draft.edge(sub, Trigger::Timer, true);
    draft.data(timer).time = Some(minutes(20.0));
    let (inner, split) = (draft.inside(sub, "S", begin()), draft.inside(sub, "P", parallel()));
    let work = [("A", 10.0), ("B", 30.0), ("C", 40.0)].map(|(name, time)| draft.task_inside(sub, name, time));
    let (join, done) = (draft.inside(sub, "J", parallel()), draft.inside(sub, "E", finish()));
    draft.chain(&[inner, split]);
    for task in work {
        draft.chain(&[split, task, join]);
    }
    draft.chain(&[join, done]);
    let clerk = draft.resource("Clerk", 1);
    draft.scenario.resources[0].fixed_cost = 7.0;
    draft.needs(work[1], How::All, &[(clerk, 1)]);
    draft.needs(work[2], How::All, &[(clerk, 1)]);
    let (results, _) = draft.played();
    assert_eq!(all(&results, [sub, work[0], work[1], work[2], join, late, end]), [(1, 0), (1, 1), (1, 0), (1, 0), (1, 0), (1, 1), (0, 0)]);
    assert_eq!((units(&results, clerk), results.resources[0].fixed_cost, length(&results)), ((1, 20, 20), 7.0, 20.0));
    assert_eq!((process(&results, 0), notes(&results)), ((1, 1, 1), vec![]));
}

/// Its second part: Y stands before Z in the queue and needs more than is free. When X, Y and Z end, Z leaves the queue before Y does, so it
/// never comes to the head.
#[test]
fn nobody_inside_begins_while_a_sub_process_ends() {
    let mut draft = Draft::new();
    let (start, sub) = (draft.start("Start", 1), draft.node("Sub", sub_process()));
    draft.flow(start, sub);
    let (timer, late) = draft.edge(sub, Trigger::Timer, true);
    draft.data(timer).time = Some(minutes(10.0));
    let split = draft.inside(sub, "P", parallel());
    let clerk = draft.resource("Clerk", 2);
    for (name, time, quantity) in [("X", 30.0, 1), ("Y", 5.0, 2), ("Z", 5.0, 1)] {
        let task = draft.task_inside(sub, name, time);
        draft.flow(split, task);
        draft.needs(task, How::All, &[(clerk, quantity)]);
    }
    let (results, _) = draft.played();
    assert_eq!((units(&results, clerk), length(&results), counts(&results, late)), ((1, 10, 20), 10.0, (1, 1)));
}

/// Who waits outside begins when those inside have left.
#[test]
fn the_clerk_of_a_sub_process_that_ends_goes_to_who_waits_outside() {
    let mut draft = Draft::new();
    let (start, sub) = (draft.start("Start", 1), draft.node("Sub", sub_process()));
    draft.flow(start, sub);
    let (timer, _) = draft.edge(sub, Trigger::Timer, true);
    draft.data(timer).time = Some(minutes(10.0));
    let within = [50.0, 50.0].map(|time| draft.task_inside(sub, "Inside", time));
    let (other, delay, outside) = (draft.start("Other", 1), draft.task("Delay", 1.0), draft.task("Outside", 30.0));
    draft.chain(&[other, delay, outside]);
    let clerk = draft.resource("Clerk", 1);
    for task in [within[0], within[1], outside] {
        draft.needs(task, How::All, &[(clerk, 1)]);
    }
    let (results, _) = draft.played();
    assert_eq!(all(&results, [within[0], within[1], outside]), [(1, 0), (1, 0), (1, 1)]);
    assert_eq!((units(&results, clerk), length(&results), notes(&results)), ((2, 40, 40), 40.0, vec![]));
}

/// A message ends all three. While nobody is in the sub-process it is lost.
#[test]
fn a_message_interrupts_a_sub_process_with_all_its_tokens() {
    for (at, completed, ends) in [(4.0, (1, 0), 4.0), (12.0, (1, 1), 12.0)] {
        let mut draft = Draft::new();
        let (start, split, sub) = (draft.start("Start", 1), draft.node("P", parallel()), draft.node("Sub", sub_process()));
        let (wait, tell, end) = (draft.task("Wait", at), draft.node("Tell", Kind::Throw(Trigger::Message)), draft.node("End", finish()));
        draft.chain(&[start, split, sub, end]);
        draft.chain(&[split, wait, tell]);
        let (event, after) = draft.edge(sub, Trigger::Message, true);
        // The event has a sender, so neither of these is looked at.
        draft.data(event).time = Some(minutes(1.0));
        draft.data(event).probability = Some(1.0);
        draft.message(tell, event);
        let inside = [8.0, 9.0, 10.0].map(|time| draft.task_inside(sub, "Inside", time));
        let (results, _) = draft.played();
        assert_eq!((counts(&results, sub), all(&results, inside), length(&results)), (completed, [completed; 3], ends));
        assert_eq!((counts(&results, after), counts(&results, end)), ((1 - completed.1, 1 - completed.1), (completed.1, completed.1)));
        assert_eq!(notes(&results), Vec::<&str>::new());
    }
}

/// It happens as often as a message comes, and the work goes on.
#[test]
fn an_event_that_does_not_interrupt_starts_a_token_for_each_message() {
    let (mut draft, a, end, _) = work_of_30(1);
    let (split, wait, tell) = (draft.node("P", parallel()), draft.task("Wait", 7.0), draft.node("Tell", Kind::Throw(Trigger::Message)));
    draft.model.flows[0].to = split;
    draft.flow(split, a);
    draft.chain(&[split, wait, tell, wait]);
    let (event, after) = draft.edge(a, Trigger::Message, false);
    let out = draft.last_flow();
    draft.message(tell, event);
    draft.lasts(40.0);
    let (results, moves) = draft.played();
    // At 35 the work is over, and nobody hears the message.
    assert_eq!(times_on(&moves, out), [7.0, 14.0, 21.0, 28.0]);
    assert_eq!(all(&results, [a, end, event, after]), [(1, 1), (1, 1), (4, 4), (4, 4)]);
}

/// Each of the three has its time, and one that interrupts is the last to happen.
#[test]
fn several_deadlines_on_one_edge_happen_in_their_order() {
    let (mut draft, a, end, clerk) = work_of_30(1);
    let edges = [(25.0, false), (20.0, true), (10.0, false), (20.0, false), (5.0, false)].map(|(time, interrupts)| {
        let (event, _) = draft.edge(a, Trigger::Timer, interrupts);
        draft.data(event).time = Some(minutes(time));
        draft.last_flow()
    });
    let (results, moves) = draft.played();
    // Of the two at 20 the one that interrupts was made first, and the other is withdrawn.
    assert_eq!(edges.map(|flow| times_on(&moves, flow)), [vec![], vec![20.0], vec![10.0], vec![], vec![5.0]]);
    assert_eq!((counts(&results, a), counts(&results, end), units(&results, clerk).1, length(&results)), ((1, 0), (0, 0), 20, 20.0));
}

/// How many of 10,000 tokens through A of 3 minutes come to each of the events on its edge, and how many complete it.
fn by_chance<const N: usize>(events: [(bool, f64); N]) -> ([f64; N], f64) {
    let mut draft = Draft::new();
    let (start, a, end) = (draft.start("Start", 10_000), draft.task("A", 3.0), draft.node("End", finish()));
    draft.chain(&[start, a, end]);
    let after = events.map(|(interrupts, share)| {
        let (event, after) = draft.edge(a, Trigger::Error, interrupts);
        draft.data(event).probability = Some(share);
        after
    });
    let (results, _) = draft.played();
    let many = |count: u64| f64::from(u32::try_from(count).unwrap());
    (after.map(|node| many(counts(&results, node).0)), many(counts(&results, a).1))
}

/// Within five standard errors of `share` of 10,000.
fn is_near(found: f64, share: f64) -> bool {
    (found - 10_000.0 * share).abs() <= 5.0 * (10_000.0 * share * (1.0 - share)).sqrt()
}

/// Those that interrupt share one draw, so each token comes to one of them at most, and each of the others has its own.
#[test]
fn events_happen_as_often_as_their_probabilities_say() {
    let ([one], completed) = by_chance([(true, 0.1)]);
    assert!(is_near(one, 0.1) && one + completed == 10_000.0, "{one} {completed}");
    let ([one], completed) = by_chance([(false, 0.1)]);
    assert!(is_near(one, 0.1) && completed == 10_000.0, "{one} {completed}");
    let ([first, second], completed) = by_chance([(true, 0.3), (true, 0.7)]);
    assert!(is_near(first, 0.3) && first + second == 10_000.0 && completed == 0.0, "{first} {second} {completed}");
    let ([stops, one, other], completed) = by_chance([(true, 0.5), (false, 0.4), (false, 0.4)]);
    assert!(is_near(stops, 0.5) && is_near(one, 0.2) && is_near(other, 0.2) && stops + completed == 10_000.0, "{stops} {one} {other}");
}

/// The deadline runs while a receive task waits for its message. The message that comes later is kept for the next token.
#[test]
fn a_deadline_ends_the_wait_for_a_message() {
    let mut draft = Draft::new();
    let (start, split, answer) = (draft.start("Start", 1), draft.node("P", parallel()), draft.node("Answer", receive()));
    let (slow, tell, end) = (draft.task("Slow", 25.0), draft.node("Tell", Kind::Throw(Trigger::Message)), draft.node("End", finish()));
    draft.data(answer).time = Some(minutes(1.0));
    draft.chain(&[start, split, answer, end]);
    draft.chain(&[split, slow, tell]);
    draft.message(tell, answer);
    let (timer, after) = draft.edge(answer, Trigger::Timer, true);
    draft.data(timer).time = Some(minutes(10.0));
    let mut run = draft.begun(Level::Time).unwrap();
    run.step(3);
    assert_eq!(run.counts(answer), Counts { started: 1, completed: 0, waiting: 1 });
    while run.counts(after).started == 0 {
        assert_eq!(run.step(1).ended, None);
    }
    // Nobody waits there any more.
    assert_eq!(run.counts(answer), Counts { started: 1, completed: 0, waiting: 0 });
    let (results, _) = draft.played();
    assert_eq!((all(&results, [answer, after, end]), length(&results), notes(&results)), ([(1, 0), (1, 1), (0, 0)], 25.0, vec![]));
}

/// What is inside an activity is what lives there: a token that an event took away is in it no more, though it was never done there.
#[test]
fn a_token_that_an_event_takes_away_is_inside_no_more() {
    let (mut draft, a, end, _) = work_of_30(1);
    let (timer, after) = draft.edge(a, Trigger::Timer, true);
    draft.data(timer).time = Some(minutes(20.0));
    let inside = |run: &Run, of: NodeId| run.inside()[of.0 as usize];
    let mut run = draft.begun(Level::Time).unwrap();
    assert_eq!(inside(&run, a), 0);
    run.step(1);
    while run.counts(a).started == 0 {
        assert_eq!(run.step(1).ended, None);
    }
    assert_eq!((inside(&run, a), inside(&run, end)), (1, 0));
    while run.step(1).ended.is_none() {}
    assert_eq!((run.counts(a).completed, inside(&run, a), inside(&run, after)), (0, 0, 0));
}

#[test]
fn a_signal_is_heard_only_while_the_activity_has_a_token() {
    for (early, wanted, ends) in [(2.0, [(1, 1), (1, 1), (0, 0)], 15.0), (8.0, [(1, 0), (0, 0), (1, 1)], 8.0)] {
        let mut draft = Draft::new();
        let (start, split) = (draft.start("Start", 1), draft.node("P", parallel()));
        let (c, stop, e1) = (draft.task("C", early), draft.node("Stop", Kind::Throw(signal("Stop"))), draft.node("E1", finish()));
        let (d, a, end) = (draft.task("D", 5.0), draft.task("A", 10.0), draft.node("End", finish()));
        draft.chain(&[start, split, c, stop, e1]);
        draft.chain(&[split, d, a, end]);
        let (_, after) = draft.edge(a, signal("Stop"), true);
        let (results, _) = draft.played();
        assert_eq!((all(&results, [a, end, after]), length(&results)), (wanted, ends), "{early}");
    }
}

/// Two tokens of the first case are in A when its signal comes, and two of the second case, which stay until their own.
#[test]
fn a_signal_interrupts_every_token_of_its_case_in_the_activity() {
    let mut draft = Draft::new();
    let (start, split, merge) = (draft.start("Start", 2), draft.node("P", parallel()), draft.node("M", exclusive()));
    draft.data(start).interval = Some(minutes(3.0));
    let (a, end) = (draft.task("A", 7.0), draft.node("End", finish()));
    let (c, stop) = (draft.task("C", 5.0), draft.node("Stop", Kind::Throw(signal("Stop"))));
    draft.chain(&[start, split, merge, a, end]);
    draft.flow(split, merge);
    draft.chain(&[split, c, stop]);
    draft.edge(a, signal("Stop"), true);
    let out = draft.last_flow();
    let (results, moves) = draft.played();
    assert_eq!((times_on(&moves, out), counts(&results, a), length(&results)), (vec![5.0, 5.0, 8.0, 8.0], (4, 0), 8.0));
}

/// The deadline of the first visit is at 15, when the token is in A for the second time.
#[test]
fn a_deadline_of_an_earlier_visit_does_not_touch_the_next_one() {
    let mut draft = Draft::new();
    let (start, a, split, end) = (draft.start("Start", 1), draft.task("A", 10.0), draft.node("P", parallel()), draft.node("End", finish()));
    // One token goes back and one ends, so A works again and again until the duration.
    draft.chain(&[start, a, split, a]);
    draft.flow(split, end);
    let (timer, after) = draft.edge(a, Trigger::Timer, true);
    draft.data(timer).time = Some(minutes(15.0));
    draft.lasts(44.0);
    let (results, _) = draft.played();
    assert_eq!((counts(&results, a), counts(&results, after), counts(&results, end)), ((5, 4), (0, 0), (4, 4)));
}

/// Work of no length is done first, and longer work is interrupted at the instant it began.
#[test]
fn a_deadline_of_no_time_lets_work_of_no_length_through() {
    for (time, completed) in [(0.0, 1), (1.0, 0)] {
        let (mut draft, a, end, _) = work_of_30(1);
        draft.data(a).time = Some(minutes(time));
        let (timer, after) = draft.edge(a, Trigger::Timer, true);
        draft.data(timer).time = Some(minutes(0.0));
        let (results, _) = draft.played();
        assert_eq!((counts(&results, a), counts(&results, end), counts(&results, after).0), ((1, completed), (completed, completed), 1 - completed));
        assert_eq!(length(&results), 0.0);
    }
}

/// A deadline at the duration itself counts, and at the first level no time is read.
#[test]
fn a_deadline_at_the_duration_counts_and_none_at_the_first_level() {
    let (mut draft, a, end, clerk) = work_of_30(1);
    let (timer, after) = draft.edge(a, Trigger::Timer, true);
    draft.data(timer).time = Some(minutes(20.0));
    draft.lasts(20.0);
    let (results, _) = draft.played();
    assert_eq!((all(&results, [a, after]), units(&results, clerk)), ([(1, 0), (1, 1)], (1, 20, 20)));
    let results = draft.results(Level::Validation);
    assert_eq!(all(&results, [a, end, timer]), [(1, 1), (1, 1), (0, 0)]);
}

#[test]
fn a_terminate_end_event_ends_its_sub_process_and_the_token_goes_on() {
    let mut draft = Draft::new();
    let (start, sub, end) = (draft.start("Start", 2), draft.node("Sub", sub_process()), draft.node("End", finish()));
    draft.data(start).interval = Some(minutes(5.0));
    let into = draft.flow(start, sub);
    let out = draft.flow(sub, end);
    let (inner, split) = (draft.inside(sub, "S", begin()), draft.inside(sub, "P", parallel()));
    let (a, stop) = (draft.task_inside(sub, "A", 10.0), draft.inside(sub, "Stop", Kind::End(Trigger::Terminate)));
    let (b, done) = (draft.task_inside(sub, "B", 30.0), draft.inside(sub, "E", finish()));
    draft.chain(&[inner, split, a, stop]);
    draft.chain(&[split, b, done]);
    let (results, moves) = draft.played();
    assert_eq!((times_on(&moves, into), times_on(&moves, out)), (vec![0.0, 5.0], vec![10.0, 15.0]));
    assert_eq!(all(&results, [sub, a, b, stop, done, end]), [(2, 2), (2, 2), (2, 0), (2, 2), (0, 0), (2, 2)]);
    assert_eq!((process(&results, 0), length(&results), notes(&results)), ((2, 2, 2), 15.0, vec![]));
}

#[test]
fn a_terminate_end_event_at_the_top_completes_its_instance() {
    let mut draft = Draft::new();
    let (start, split) = (draft.start("Start", 1), draft.node("P", parallel()));
    let (a, b, c) = (draft.task("A", 10.0), draft.task("B", 30.0), draft.task("C", 5.0));
    let (stop, join, end) = (draft.node("T", Kind::End(Trigger::Terminate)), draft.node("J", parallel()), draft.node("End", finish()));
    draft.chain(&[start, split, a, stop]);
    draft.chain(&[split, b, join]);
    draft.chain(&[split, c, join, end]);
    let (results, _) = draft.played();
    assert_eq!(all(&results, [b, join, stop, end]), [(1, 0), (1, 0), (1, 1), (0, 0)]);
    assert_eq!((process(&results, 0), length(&results), notes(&results)), ((1, 1, 1), 10.0, vec![]));
}

/// Two tokens wait at a join and one works when the first instance ends. The second one is two minutes old then, and goes on until its own end.
#[test]
fn a_terminate_end_event_takes_those_at_a_join_with_it_and_no_other_instance() {
    let mut draft = Draft::new();
    let (start, split) = (draft.start("Start", 2), draft.node("P", parallel()));
    draft.data(start).interval = Some(minutes(8.0));
    let (a, stop) = (draft.wait("A", Trigger::Timer, 10.0), draft.node("T", Kind::End(Trigger::Terminate)));
    let (join, end) = (draft.node("J", parallel()), draft.node("End", finish()));
    let branches = [1.0, 2.0, 20.0].map(|time| draft.task("Branch", time));
    draft.chain(&[start, split, a, stop]);
    for branch in branches {
        draft.chain(&[split, branch, join]);
    }
    draft.flow(join, end);
    let (results, _) = draft.played();
    assert_eq!(all(&results, branches), [(2, 2), (2, 2), (2, 0)]);
    assert_eq!((counts(&results, join), counts(&results, stop), counts(&results, end)), ((4, 0), (2, 2), (0, 0)));
    assert_eq!((process(&results, 0), length(&results), notes(&results)), ((2, 2, 2), 18.0, vec![]));
}

/// In stands in Out, and the error end event in In.
fn failing(with_event: bool) -> (Draft, [NodeId; 5], Option<NodeId>) {
    let mut draft = Draft::new();
    let (start, outer, end) = (draft.start("Start", 1), draft.node("Out", sub_process()), draft.node("End", finish()));
    draft.chain(&[start, outer, end]);
    let after = with_event.then(|| draft.edge(outer, Trigger::Error, true).1);
    let (begins, inner, done) = (draft.inside(outer, "S", begin()), draft.inside(outer, "In", sub_process()), draft.inside(outer, "E", finish()));
    draft.chain(&[begins, inner, done]);
    let (first, split, a) = (draft.inside(inner, "S", begin()), draft.inside(inner, "P", parallel()), draft.task_inside(inner, "A", 10.0));
    let (error, b) = (draft.inside(inner, "Failed", Kind::End(Trigger::Error)), draft.task_inside(inner, "B", 30.0));
    let last = draft.inside(inner, "E", finish());
    draft.chain(&[first, split, a, error]);
    draft.chain(&[split, b, last]);
    (draft, [outer, inner, b, error, end], after)
}

#[test]
fn an_error_goes_outward_to_the_sub_process_that_takes_it() {
    let (draft, nodes, after) = failing(true);
    let (results, _) = draft.played();
    assert_eq!((all(&results, nodes), counts(&results, after.unwrap())), ([(1, 0), (1, 0), (1, 0), (1, 1), (0, 0)], (1, 1)));
    assert_eq!((process(&results, 0), length(&results), notes(&results)), ((1, 1, 1), 10.0, vec![]));
    // Nobody takes it, and the whole instance ends.
    let (draft, nodes, _) = failing(false);
    let (results, _) = draft.played();
    assert_eq!(all(&results, nodes), [(1, 0), (1, 0), (1, 0), (1, 1), (0, 0)]);
    assert_eq!((process(&results, 0), length(&results), notes(&results)), ((1, 1, 0), 10.0, vec![]));
}

/// The first error event takes it. The other has a sender too, so neither its time nor its probability counts.
#[test]
fn of_two_error_events_the_first_takes_the_error() {
    let (mut draft, nodes, first) = failing(true);
    let (event, second) = draft.edge(nodes[0], Trigger::Error, true);
    draft.data(event).time = Some(minutes(2.0));
    draft.data(event).probability = Some(1.0);
    let (results, _) = draft.played();
    assert_eq!((counts(&results, first.unwrap()), counts(&results, second), length(&results)), ((1, 1), (0, 0), 10.0));
}

//! The ways of tokens: gateways, joins and sub-processes. A test that names a vector holds what says of it, its
//! times by the moves along the flows.

use diacraft_sim::{Ended, FlowId, FlowRule, Kind, Level, NodeId, NoteKind, Place, ProcessId, Results, Trigger};

use crate::models::{Draft, begin, counts, exclusive, finish, inclusive, length, minutes, notes, parallel, sub_process, times_on, two_orders, work};

/// Created, completed, and at the end events of the only process.
fn process(results: &Results) -> (u64, u64, u64) {
    let process = &results.processes[0];
    (process.created, process.completed, process.at_ends)
}

#[test]
fn a_split_without_a_join_brings_more_tokens_to_the_end_than_started() {
    let mut draft = Draft::new();
    let (start, split, end) = (draft.start("Start", 10), draft.node("P", parallel()), draft.node("E", finish()));
    draft.chain(&[start, split, end]);
    draft.flow(split, end);
    let results = draft.results(Level::Validation);
    assert_eq!((process(&results), counts(&results, end)), ((10, 10, 20), (20, 20)));
    assert_eq!((results.ended, length(&results)), (Some(Ended::Done), 0.0));
    assert_eq!(notes(&results), ["10 tokens started in Orders and 20 reached an end event. A split may lack its join."]);
    assert_eq!((results.notes[0].at, results.notes[0].kind), (Place::Process(ProcessId(0)), NoteKind::MoreEnds));
}

/// The process at the first level.
#[test]
fn the_ways_after_an_exclusive_gateway_add_up_to_what_came() {
    let mut draft = Draft::new();
    let (start, t1, x) = (draft.start("Start", 1_000), draft.task("T1", 60.0), draft.node("X", exclusive()));
    let (t2, t3, end) = (draft.task("T2", 120.0), draft.task("T3", 180.0), draft.node("End", finish()));
    draft.chain(&[start, t1, x, t2, end]);
    draft.chain(&[x, t3, end]);
    let results = draft.results(Level::Validation);
    let (second, third) = (counts(&results, t2).0, counts(&results, t3).0);
    assert_eq!((counts(&results, t1), second + third), ((1_000, 1_000), 1_000));
    assert!(second > 0 && third > 0, "{second} {third}");
    assert_eq!((process(&results), length(&results)), ((1_000, 1_000, 1_000), 0.0));
}

/// Each share within five standard errors.
#[test]
fn tokens_divide_by_the_probabilities_of_the_flows() {
    let rows: [(&[Option<f64>], &[f64]); 2] = [(&[Some(0.4), None, None], &[0.4, 0.3, 0.3]), (&[None; 4], &[0.25; 4])];
    for (shares, wanted) in rows {
        let mut draft = Draft::new();
        let (start, x, end) = (draft.start("Start", 10_000), draft.node("X", exclusive()), draft.node("End", finish()));
        draft.flow(start, x);
        let flows: Vec<_> = shares.iter().map(|share| draft.ruled(x, end, FlowRule::Always, *share)).collect();
        let results = draft.results(Level::Validation);
        for (flow, share) in flows.iter().zip(wanted.iter().copied()) {
            let taken = f64::from(u32::try_from(results.flows[flow.0 as usize]).unwrap());
            let error = (10_000.0 * share * (1.0 - share)).sqrt();
            assert!((taken - 10_000.0 * share).abs() <= 5.0 * error, "{share}: {taken}");
        }
    }
}

#[test]
fn a_parallel_split_and_its_join_give_one_token_for_each_arrival() {
    let mut draft = Draft::new();
    let (start, p1) = (draft.start("Start", 2), draft.node("P1", parallel()));
    draft.data(start).interval = Some(minutes(4.0));
    draft.flow(start, p1);
    let branches = [10.0, 30.0, 20.0].map(|time| draft.task("Branch", time));
    let (p2, d, end) = (draft.node("P2", parallel()), draft.task("D", 5.0), draft.node("End", finish()));
    let into = branches.map(|branch| {
        draft.flow(p1, branch);
        draft.flow(branch, p2)
    });
    let (joined, done) = (draft.flow(p2, d), draft.flow(d, end));
    let (results, moves) = draft.stepped(Level::Time, 100);
    assert_eq!(into.map(|flow| times_on(&moves, flow)), [vec![10.0, 14.0], vec![30.0, 34.0], vec![20.0, 24.0]]);
    assert_eq!((times_on(&moves, joined), times_on(&moves, done)), (vec![30.0, 34.0], vec![35.0, 39.0]));
    assert_eq!((length(&results), counts(&results, p2), counts(&results, d)), (39.0, (6, 6), (2, 2)));
    assert_eq!((process(&results), notes(&results)), ((2, 2, 2), vec![]));
}

#[test]
fn two_start_events_never_meet_at_a_join() {
    let mut draft = Draft::new();
    let (s1, s2, join) = (draft.start("S1", 1), draft.start("S2", 1), draft.node("J", parallel()));
    let end = draft.node("End", finish());
    draft.chain(&[s1, join, end]);
    draft.flow(s2, join);
    let results = draft.results(Level::Time);
    assert_eq!((length(&results), results.ended), (0.0, Some(Ended::Done)));
    assert_eq!((counts(&results, join), counts(&results, end), process(&results)), ((2, 0), (0, 0), (2, 0, 0)));
    assert_eq!(notes(&results), ["2 tokens wait at J for a branch that never comes."]);
    assert_eq!((results.notes[0].at, results.notes[0].kind), (Place::Node(join), NoteKind::WaitAtJoin));
}

#[test]
fn a_token_too_many_waits_for_the_next_round() {
    let mut draft = Draft::new();
    let (start, p, m) = (draft.start("Start", 1), draft.node("P", parallel()), draft.node("M", exclusive()));
    let (a, join, end) = (draft.task("A", 5.0), draft.node("J", parallel()), draft.node("End", finish()));
    draft.chain(&[start, p, m]);
    draft.flow(p, m);
    draft.chain(&[p, a, join]);
    let early = draft.flow(m, join);
    let joined = draft.flow(join, end);
    let (results, moves) = draft.stepped(Level::Time, 100);
    assert_eq!((times_on(&moves, early), times_on(&moves, joined)), (vec![0.0, 0.0], vec![5.0]));
    assert_eq!((length(&results), counts(&results, join), counts(&results, end)), (5.0, (3, 2), (1, 1)));
    assert_eq!((process(&results), notes(&results)), ((1, 0, 1), vec!["1 token waits at J for a branch that never comes."]));
}

/// Tokens of all arrivals stand on both flows of the join, and those of one arrival never on both.
#[test]
fn an_exclusive_split_into_a_parallel_join_waits_for_ever() {
    let mut draft = Draft::new();
    let (start, x, join) = (draft.start("Start", 100), draft.node("X", exclusive()), draft.node("J", parallel()));
    draft.chain(&[start, x, join]);
    let other = draft.flow(x, join);
    let results = draft.results(Level::Validation);
    assert!((1..100).contains(&results.flows[other.0 as usize]));
    assert_eq!((counts(&results, join), process(&results)), ((100, 0), (100, 0, 0)));
    assert_eq!(notes(&results), ["100 tokens wait at J for a branch that never comes."]);
}

/// The forty instances stem from one arrival, and the flows of the join inside have tokens of different ones.
#[test]
fn instances_of_a_sub_process_do_not_mix_at_a_join_inside() {
    let mut draft = Draft::new();
    let (start, p, sub) = (draft.start("Start", 1), draft.node("P", parallel()), draft.node("Sub", sub_process()));
    draft.flow(start, p);
    for _ in 0..40 {
        draft.flow(p, sub);
    }
    let (inner, x, join) = (draft.inside(sub, "S", begin()), draft.inside(sub, "X", exclusive()), draft.inside(sub, "J", parallel()));
    draft.chain(&[inner, x, join]);
    let other = draft.flow(x, join);
    let results = draft.results(Level::Time);
    assert!((1..40).contains(&results.flows[other.0 as usize]));
    assert_eq!((counts(&results, sub), counts(&results, join)), ((40, 0), (40, 0)));
    assert_eq!(notes(&results), ["40 tokens wait at J for a branch that never comes."]);
}

/// The token goes on from the sub-process when its slowest branch is done, and once.
#[test]
fn a_split_inside_a_sub_process_joins_there() {
    let mut draft = Draft::new();
    let (start, sub, end) = (draft.start("Start", 2), draft.node("Sub", sub_process()), draft.node("End", finish()));
    draft.flow(start, sub);
    let out = draft.flow(sub, end);
    let (inner, split) = (draft.inside(sub, "S", begin()), draft.inside(sub, "P1", parallel()));
    let (a, b) = (draft.task_inside(sub, "A", 10.0), draft.task_inside(sub, "B", 30.0));
    let (join, done) = (draft.inside(sub, "P2", parallel()), draft.inside(sub, "E", finish()));
    draft.chain(&[inner, split, a, join, done]);
    draft.chain(&[split, b, join]);
    let (results, moves) = draft.stepped(Level::Time, 100);
    assert_eq!((times_on(&moves, out), length(&results)), (vec![30.0, 30.0], 30.0));
    assert_eq!((counts(&results, sub), counts(&results, join), counts(&results, done)), ((2, 2), (4, 4), (2, 2)));
    // An end inside is no end of the process.
    assert_eq!((process(&results), notes(&results)), ((2, 2, 2), vec![]));
}

/// The inner one ends last and both go on in the same moment.
#[test]
fn a_sub_process_in_a_sub_process_ends_with_it() {
    let mut draft = Draft::new();
    let (start, outer, end) = (draft.start("Start", 1), draft.node("Out", sub_process()), draft.node("End", finish()));
    draft.flow(start, outer);
    let out = draft.flow(outer, end);
    let (begins, inner) = (draft.inside(outer, "S", begin()), draft.inside(outer, "In", sub_process()));
    draft.flow(begins, inner);
    // Without a start event, each element without an incoming flow gets a token, and one without an outgoing flow ends it.
    let (a, b) = (draft.task_inside(inner, "A", 10.0), draft.task_inside(inner, "B", 25.0));
    let (results, moves) = draft.stepped(Level::Time, 100);
    assert_eq!((times_on(&moves, out), length(&results)), (vec![25.0], 25.0));
    assert_eq!([outer, inner, a, b, end].map(|node| counts(&results, node)), [(1, 1); 5]);
    assert_eq!((process(&results), notes(&results)), ((1, 1, 1), vec![]));
}

/// Elements that stand in a ring, with no start event.
#[test]
fn a_sub_process_in_which_nothing_can_begin_is_passed_at_once() {
    let mut draft = Draft::new();
    let (start, sub, end) = (draft.start("Start", 3), draft.node("Sub", sub_process()), draft.node("End", finish()));
    draft.chain(&[start, sub, end]);
    let (a, b) = (draft.task_inside(sub, "A", 10.0), draft.task_inside(sub, "B", 10.0));
    draft.chain(&[a, b, a]);
    let results = draft.results(Level::Time);
    assert_eq!((length(&results), counts(&results, sub), counts(&results, a)), (0.0, (3, 3), (0, 0)));
    assert_eq!(process(&results), (3, 3, 3));
}

/// It shows no content, so it is work with a time of its own.
#[test]
fn a_sub_process_without_content_takes_its_own_time() {
    let mut draft = Draft::new();
    let (start, sub, end) = (draft.start("Start", 1), draft.node("Sub", sub_process()), draft.node("End", finish()));
    draft.chain(&[start, sub, end]);
    draft.data(sub).time = Some(minutes(7.0));
    let results = draft.results(Level::Time);
    assert_eq!((length(&results), counts(&results, sub), process(&results)), (7.0, (1, 1), (1, 1, 1)));
}

/// A catching event stays for its time, one without a time not at all, and at the first level neither does.
#[test]
fn a_catching_event_keeps_a_token_until_it_happens() {
    let mut draft = Draft::new();
    let caught = || Kind::Catch(Trigger::Timer);
    let (start, late, at_once) = (draft.start("Start", 1), draft.node("Late", caught()), draft.node("At once", caught()));
    let end = draft.node("End", finish());
    draft.data(late).time = Some(minutes(12.0));
    draft.chain(&[start, late, at_once, end]);
    for (level, wanted) in [(Level::Validation, 0.0), (Level::Time, 12.0)] {
        let results = draft.results(level);
        assert_eq!((length(&results), counts(&results, late), counts(&results, end)), (wanted, (1, 1), (1, 1)), "{level:?}");
    }
}

/// How often each flow out of `kind` is taken by one token.
fn taken(kind: Kind, flows: &[(FlowRule, Option<f64>)]) -> Vec<u64> {
    let mut draft = Draft::new();
    let (start, from, end) = (draft.start("Start", 1), draft.node("A", kind), draft.node("End", finish()));
    draft.flow(start, from);
    for (rule, share) in flows {
        draft.ruled(from, end, *rule, *share);
    }
    draft.results(Level::Time).flows.split_off(1)
}

/// The first three rows are the ones for an inclusive split.
#[test]
fn an_inclusive_split_where_no_flow_is_drawn_takes_the_default() {
    use FlowRule::{Always, Default};
    let of = |flows: &[(FlowRule, Option<f64>)]| taken(inclusive(), flows);
    assert_eq!(of(&[(Always, Some(0.0)), (Always, Some(0.0)), (Default, None)]), [0, 0, 1]);
    assert_eq!(of(&[(Always, Some(0.0)), (Always, Some(0.0)), (Always, Some(0.0))]), [1, 0, 0]);
    assert_eq!(of(&[(Always, Some(1.0)), (Always, Some(0.0)), (Default, Some(1.0))]), [1, 0, 0]);
    assert_eq!(of(&[(Always, Some(1.0)), (Always, Some(1.0)), (Always, Some(1.0))]), [1, 1, 1]);
}

#[test]
fn an_activity_takes_its_plain_flows_and_draws_those_with_a_condition() {
    use FlowRule::{Always, Condition, Default};
    let of = |flows: &[(FlowRule, Option<f64>)]| taken(work(), flows);
    assert_eq!(of(&[(Always, None), (Condition, Some(1.0)), (Default, None)]), [1, 1, 0]);
    assert_eq!(of(&[(Always, None), (Condition, Some(0.0)), (Default, None)]), [1, 0, 1]);
    assert_eq!(of(&[(Always, None), (Condition, Some(0.0))]), [1, 0]);
    assert_eq!(of(&[(Condition, Some(0.0)), (Condition, Some(0.0))]), [1, 0]);
}

/// A condition there is not read.
#[test]
fn every_flow_out_of_an_event_or_a_parallel_gateway_is_taken() {
    let event = Kind::Throw(Trigger::None);
    for kind in [event, parallel()] {
        assert_eq!(taken(kind, &[(FlowRule::Always, None), (FlowRule::Condition, Some(0.0)), (FlowRule::Default, None)]), [1, 1, 1]);
    }
}

/// The ways of one token stand in the order of the flows. The first token's way to the gateway is made before the second arrival, so it
/// splits first.
#[test]
fn the_ways_of_a_split_are_made_in_the_order_of_the_flows() {
    let mut draft = Draft::new();
    let (start, p, end) = (draft.start("Start", 2), draft.node("P", parallel()), draft.node("End", finish()));
    draft.flow(start, p);
    for _ in 0..3 {
        draft.flow(p, end);
    }
    let (_, moves) = draft.stepped(Level::Time, 100);
    let flows: Vec<_> = moves.iter().map(|step| step.flow.0).collect();
    assert_eq!(flows, [0, 1, 2, 3, 0, 1, 2, 3]);
}

#[test]
fn a_loop_that_goes_back_half_the_time_ends() {
    let mut draft = Draft::new();
    let (start, a, x) = (draft.start("Start", 1_000), draft.task("A", 1.0), draft.node("X", exclusive()));
    let end = draft.node("End", finish());
    draft.chain(&[start, a, x]);
    let back = draft.share(x, a, 0.5);
    draft.flow(x, end);
    let results = draft.results(Level::Time);
    let again = results.flows[back.0 as usize];
    assert_eq!((counts(&results, a), process(&results)), ((1_000 + again, 1_000 + again), (1_000, 1_000, 1_000)));
    assert!(again > 0 && length(&results) > 1.0);
}

/// An activity without an incoming flow has arrivals of its own.
#[test]
fn tokens_arrive_at_an_activity_that_nothing_leads_to() {
    let mut draft = Draft::new();
    let (a, end) = (draft.task("A", 10.0), draft.node("End", finish()));
    draft.data(a).arrivals = Some(3);
    draft.data(a).interval = Some(minutes(2.0));
    let done = draft.flow(a, end);
    let (results, moves) = draft.stepped(Level::Time, 100);
    assert_eq!((times_on(&moves, done), counts(&results, a)), (vec![10.0, 12.0, 14.0], (3, 3)));
}

/// At the level of times.
#[test]
fn nobody_waits_while_resources_are_not_looked_at() {
    let (mut draft, a, end) = two_orders();
    draft.scenario.nodes[0].arrivals = Some(3);
    draft.data(NodeId(0)).interval = Some(minutes(10.0));
    draft.data(a).time = Some(minutes(25.0));
    let (results, moves) = draft.stepped(Level::Time, 100);
    assert_eq!((length(&results), counts(&results, a), counts(&results, end)), (45.0, (3, 3), (3, 3)));
    assert_eq!((times_on(&moves, FlowId(0)), times_on(&moves, FlowId(1))), (vec![0.0, 10.0, 20.0], vec![25.0, 35.0, 45.0]));
}

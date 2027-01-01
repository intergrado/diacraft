//! The vectors of the ways of tokens: gateways, joins, loops, the arrivals and the draws.

use diacraft_sim::{Distribution, Ended, FlowId, FlowRule, Level, Limit, NodeId, NotRun, Place, Results, Ticks, TimeUnit, Timing, Weight, shares};

use super::{all, close, times};
use crate::models::{Draft, counts, endless, exclusive, finish, inclusive, length, minutes, notes, parallel, process, times_on, two_orders};

/// The flows out of the split: the probability of each, and which is the default flow.
type Split = [(Option<f64>, bool); 3];

/// The flows that leave one activity, each with its rule and its share.
type Leaving<'a> = &'a [(FlowRule, Option<f64>)];

#[test]
fn v1_flows_without_a_probability_share_what_is_left_equally() {
    let rows: [(&[Option<f64>], &[f64]); 2] = [(&[Some(0.4), None, None], &[0.4, 0.3, 0.3]), (&[None; 4], &[0.25; 4])];
    for (set, wanted) in rows {
        let mut draft = Draft::new();
        let (start, x, end) = (draft.start("Start", 10_000), draft.node("X", exclusive()), draft.node("End", finish()));
        draft.flow(start, x);
        let flows: Vec<FlowId> = set.iter().map(|share| draft.ruled(x, end, FlowRule::Always, *share)).collect();
        let found = shares(&draft.model, &draft.scenario, x);
        assert!(found.len() == wanted.len() && found.iter().zip(wanted).all(|(found, wanted)| close(*found, *wanted)), "{found:?}");
        let results = draft.results(Level::Validation);
        assert_eq!(flows.iter().map(|flow| results.flows[flow.0 as usize]).sum::<u64>(), 10_000);
        // Each share of the 10,000 tokens is within five standard errors.
        for (flow, share) in flows.iter().zip(wanted) {
            let taken = f64::from(u32::try_from(results.flows[flow.0 as usize]).unwrap());
            assert!((taken - 10_000.0 * share).abs() <= 5.0 * (10_000.0 * share * (1.0 - share)).sqrt(), "{share}: {taken}");
        }
    }
}

/// The routes of four tokens are fixed by the first seed that sends two each way.
#[test]
fn v2_the_times_of_tasks_add_up_to_the_total_of_the_process() {
    let mut draft = Draft::new();
    let (start, t1, x) = (draft.start("Start", 4), draft.task("T1", 60.0), draft.node("X", exclusive()));
    let (t2, t3, end) = (draft.task("T2", 120.0), draft.task("T3", 180.0), draft.node("End", finish()));
    draft.chain(&[start, t1, x, t2, end]);
    draft.chain(&[x, t3, end]);
    let results = (1..100)
        .map(|seed| {
            draft.scenario.seed = seed;
            draft.results(Level::Time)
        })
        .find(|results| counts(results, t2).0 == 2)
        .expect("a seed below 100 sends two tokens each way");
    assert_eq!(all(&results, [t1, t2, t3]), [(4, 4), (2, 2), (2, 2)]);
    assert_eq!([t1, t2, t3].map(|node| times(&results, node).4), [240.0, 240.0, 360.0]);
    let process = &results.processes[0];
    assert_eq!(process.task_total, 840 * 60_000_000);
    let (_, least, most, average, _) = super::figures(&process.time);
    assert_eq!((least, most, average), (180.0, 240.0, 210.0));
}

#[test]
fn v5_a_split_without_a_join_brings_more_tokens_to_the_end_than_were_created() {
    let mut draft = Draft::new();
    let (start, split, end) = (draft.start("Start", 10), draft.node("P", parallel()), draft.node("E", finish()));
    draft.chain(&[start, split, end]);
    draft.flow(split, end);
    let results = draft.results(Level::Validation);
    assert_eq!((counts(&results, end), process(&results, 0)), ((20, 20), (10, 10, 20)));
    assert_eq!(notes(&results), ["10 tokens started in Orders and 20 reached an end event. A split may lack its join."]);
}

#[test]
fn v9_arrivals_without_a_number_go_on_until_the_duration_and_not_at_it() {
    let (mut draft, ..) = two_orders();
    draft.data(NodeId(0)).arrivals = None;
    draft.data(NodeId(0)).interval = Some(minutes(5.0));
    let Err(NotRun::Stopped(found)) = draft.begun(Level::Time) else { panic!("a run without an end is not stopped") };
    assert_eq!((found[0].weight, found[0].at), (Weight::Stops, Place::Node(NodeId(0))));
    assert_eq!(found[0].words, "Start never stops. Give it a number of arrivals, or give the scenario a duration.");
    for (duration, wanted) in [(12.0, vec![0.0, 5.0, 10.0]), (10.0, vec![0.0, 5.0])] {
        draft.lasts(duration);
        let (results, moves) = draft.stepped(Level::Time, 100);
        assert_eq!((times_on(&moves, FlowId(0)), length(&results)), (wanted, duration));
        assert_eq!(results.ended, Some(Ended::Duration));
    }
}

#[test]
fn v11_a_parallel_split_and_its_join_give_one_token_for_each_arrival() {
    let mut draft = Draft::new();
    let (start, p1) = (draft.start("Start", 2), draft.node("P1", parallel()));
    draft.data(start).interval = Some(minutes(4.0));
    draft.flow(start, p1);
    let branches = [("A", 10.0), ("B", 30.0), ("C", 20.0)].map(|(name, time)| draft.task(name, time));
    let (p2, d, end) = (draft.node("P2", parallel()), draft.task("D", 5.0), draft.node("End", finish()));
    for branch in branches {
        draft.flow(p1, branch);
        draft.flow(branch, p2);
    }
    draft.chain(&[p2, d, end]);
    let results = draft.results(Level::Time);
    assert_eq!((length(&results), counts(&results, p2), counts(&results, d)), (39.0, (6, 6), (2, 2)));
    // The times at P2 are 0, 0, 10, 10, 20 and 20.
    let (count, least, most, average, total) = times(&results, p2);
    assert_eq!((count, least, most, average, total), (6, 0.0, 20.0, 10.0, 60.0));
    assert!(close(results.nodes[p2.0 as usize].time.deviation / 60_000_000.0, (400.0_f64 / 6.0).sqrt()));
    assert_eq!(times(&results, d), (2, 5.0, 5.0, 5.0, 10.0));
    let outcome = &results.processes[0];
    assert_eq!((outcome.created, outcome.completed, outcome.task_total), (2, 2, 130 * 60_000_000));
    assert_eq!(super::figures(&outcome.time), (2, 35.0, 35.0, 35.0, 70.0));
    assert_eq!(notes(&results), Vec::<&str>::new());
}

#[test]
fn v12_two_start_events_never_meet_at_a_join() {
    let mut draft = Draft::new();
    let (s1, s2, join) = (draft.start("S1", 1), draft.start("S2", 1), draft.node("J", parallel()));
    let end = draft.node("End", finish());
    draft.chain(&[s1, join, end]);
    draft.flow(s2, join);
    let results = draft.results(Level::Time);
    assert_eq!((length(&results), counts(&results, join), counts(&results, end)), (0.0, (2, 0), (0, 0)));
    assert_eq!(process(&results, 0), (2, 0, 0));
    assert_eq!(notes(&results), ["2 tokens wait at J for a branch that never comes."]);
}

#[test]
fn v13_a_token_too_many_waits_at_a_join_for_ever() {
    let mut draft = Draft::new();
    let (start, p, m) = (draft.start("Start", 1), draft.node("P", parallel()), draft.node("M", exclusive()));
    let (a, join, end) = (draft.task("A", 5.0), draft.node("J", parallel()), draft.node("End", finish()));
    draft.chain(&[start, p, m]);
    draft.flow(p, m);
    draft.chain(&[p, a, join]);
    draft.chain(&[m, join, end]);
    let results = draft.results(Level::Time);
    assert_eq!((length(&results), counts(&results, join), counts(&results, end)), (5.0, (3, 2), (1, 1)));
    let (count, least, most, ..) = times(&results, join);
    assert_eq!((count, least, most, process(&results, 0)), (2, 0.0, 5.0, (1, 0, 1)));
    assert_eq!(notes(&results), ["1 token waits at J for a branch that never comes."]);
}

#[test]
fn v14_an_inclusive_join_goes_on_when_nothing_can_still_come() {
    let (yes, no, open) = (Some(1.0), Some(0.0), None);
    let rows: [(Split, &[usize], &[f64], f64); 5] = [
        ([(yes, false), (yes, false), (no, false)], &[0, 1], &[0.0, 20.0], 30.0),
        ([(no, false), (no, false), (open, true)], &[2], &[0.0], 50.0),
        ([(no, false), (no, false), (no, false)], &[0], &[0.0], 10.0),
        ([(yes, false), (no, false), (yes, true)], &[0], &[0.0], 10.0),
        ([(yes, false), (yes, false), (yes, false)], &[0, 1, 2], &[0.0, 20.0, 40.0], 50.0),
    ];
    for (split, taken, waited, ends) in rows {
        let mut draft = Draft::new();
        let (start, i1) = (draft.start("Start", 1), draft.node("I1", inclusive()));
        draft.flow(start, i1);
        let branches = [("A", 10.0), ("B", 30.0), ("C", 50.0)].map(|(name, time)| draft.task(name, time));
        let (i2, end) = (draft.node("I2", inclusive()), draft.node("End", finish()));
        for (branch, (share, is_default)) in branches.iter().zip(split) {
            draft.ruled(i1, *branch, if is_default { FlowRule::Default } else { FlowRule::Always }, share);
            draft.flow(*branch, i2);
        }
        draft.flow(i2, end);
        let results = draft.results(Level::Time);
        let took: Vec<usize> = (0..3).filter(|at| counts(&results, branches[*at]).1 == 1).collect();
        assert_eq!((&took[..], length(&results), counts(&results, end)), (taken, ends, (1, 1)), "{split:?}");
        let (count, least, most, _, total) = times(&results, i2);
        assert_eq!((count, least, most, total), (waited.len() as u64, waited[0], waited[waited.len() - 1], waited.iter().sum::<f64>()), "{split:?}");
        assert_eq!(notes(&results), Vec::<&str>::new(), "{split:?}");
    }
}

#[test]
fn v15_a_join_waits_for_a_token_that_then_goes_elsewhere() {
    let mut draft = Draft::new();
    let (start, i1) = (draft.start("Start", 1), draft.node("I1", inclusive()));
    let (a, b, i2) = (draft.task("A", 10.0), draft.task("B", 30.0), draft.node("I2", inclusive()));
    let (x, e1, e2) = (draft.node("X", exclusive()), draft.node("E1", finish()), draft.node("E2", finish()));
    draft.flow(start, i1);
    draft.share(i1, a, 1.0);
    draft.share(i1, b, 1.0);
    draft.flow(a, i2);
    draft.flow(b, x);
    draft.share(x, i2, 0.0);
    draft.flow(x, e2);
    draft.flow(i2, e1);
    let results = draft.results(Level::Time);
    assert_eq!((times(&results, i2), counts(&results, e1), counts(&results, e2)), ((1, 20.0, 20.0, 20.0, 20.0), (1, 1), (1, 1)));
    let (_, least, most, ..) = super::figures(&results.processes[0].time);
    assert_eq!((length(&results), least, most), (30.0, 30.0, 30.0));
    assert_eq!(notes(&results), ["1 token started in Orders and 2 reached an end event. A split may lack its join."]);
}

#[test]
fn v16_a_token_that_can_reach_an_empty_and_a_filled_flow_does_not_hold_the_join() {
    let mut draft = Draft::new();
    let (start, p, m) = (draft.start("Start", 1), draft.node("P", parallel()), draft.node("M", exclusive()));
    let (b, x, i2) = (draft.task("B", 30.0), draft.node("X", exclusive()), draft.node("I2", inclusive()));
    let end = draft.node("End", finish());
    draft.chain(&[start, p, m]);
    draft.flow(p, b);
    draft.flow(b, x);
    draft.share(x, i2, 0.0);
    draft.flow(x, m);
    draft.flow(m, i2);
    let out = draft.flow(i2, end);
    let (results, moves) = draft.stepped(Level::Time, 100);
    assert_eq!((times_on(&moves, out), times(&results, i2)), (vec![0.0, 30.0], (2, 0.0, 0.0, 0.0, 0.0)));
    assert_eq!((counts(&results, end), length(&results)), ((2, 2), 30.0));
}

/// The loop of the vector V17, whose task takes `time`, run without a duration: it ends at a limit.
fn loop_without_duration(time: f64) -> (Results, NodeId) {
    let (draft, a, _) = endless(time);
    (draft.results(Level::Time), a)
}

/// A loop without a duration ends at the limit of time.
fn ends_after_100_years(time: f64, completed: u64) {
    let (results, a) = loop_without_duration(time);
    assert_eq!((results.ended, results.at), (Some(Ended::Limit(Limit::Time)), Ticks::MOST));
    assert_eq!(counts(&results, a), (completed + 1, completed));
}

#[test]
fn v17_a_loop_ends_at_the_duration_or_at_a_limit() {
    let (mut draft, a, end) = endless(10.0);
    draft.lasts(35.0);
    let results = draft.results(Level::Time);
    assert_eq!((counts(&results, a), counts(&results, end)), ((4, 3), (0, 0)));
    assert_eq!(times(&results, a), (3, 10.0, 10.0, 10.0, 30.0));
    assert_eq!(notes(&results), ["1 token was still in the process when the run ended."]);
    ends_after_100_years(60.0, 875_999);
    let (results, _) = loop_without_duration(0.0);
    assert_eq!((results.ended, length(&results)), (Some(Ended::Limit(Limit::Events)), 0.0));
}

#[test]
#[ignore = "16 million events; the loop of 60 minutes in v17 shows the same with a sixth of them"]
fn v17_a_loop_of_ten_minutes_ends_after_100_years() {
    ends_after_100_years(10.0, 5_255_999);
}

#[test]
fn v33_work_that_ends_at_the_duration_counts_and_none_begins_then() {
    let mut draft = Draft::new();
    let start = draft.node("Start", crate::models::begin());
    let (a, b, end) = (draft.task("A", 10.0), draft.task("B", 5.0), draft.node("End", finish()));
    draft.data(start).interval = Some(minutes(10.0));
    draft.chain(&[start, a, b, end]);
    draft.lasts(20.0);
    let results = draft.results(Level::Time);
    let outcome = &results.processes[0];
    assert_eq!((outcome.created, outcome.completed), (2, 1));
    assert_eq!(super::figures(&outcome.time), (1, 15.0, 15.0, 15.0, 15.0));
    assert_eq!(all(&results, [a, b, end]), [(2, 2), (2, 1), (1, 1)]);
    assert_eq!(notes(&results), ["1 token was still in the process when the run ended."]);
}

#[test]
fn v37_flows_out_of_an_activity_are_taken_by_their_rules() {
    let (always, condition, default) = (FlowRule::Always, FlowRule::Condition, FlowRule::Default);
    let rows: [(Leaving<'_>, &[u64]); 4] = [
        (&[(always, None), (condition, Some(1.0)), (default, None)], &[1, 1, 0]),
        (&[(always, None), (condition, Some(0.0)), (default, None)], &[1, 0, 1]),
        (&[(always, None), (condition, Some(0.0))], &[1, 0]),
        (&[(condition, Some(0.0)), (condition, Some(0.0))], &[1, 0]),
    ];
    for (flows, taken) in rows {
        let mut draft = Draft::new();
        let (start, a) = (draft.start("Start", 1), draft.task("A", 1.0));
        draft.flow(start, a);
        let ids: Vec<FlowId> = flows
            .iter()
            .map(|(rule, share)| {
                let end = draft.node("End", finish());
                draft.ruled(a, end, *rule, *share)
            })
            .collect();
        let results = draft.results(Level::Time);
        let went: Vec<u64> = ids.iter().map(|flow| results.flows[flow.0 as usize]).collect();
        assert_eq!(went, taken, "{flows:?}");
    }
}

#[test]
fn v40_a_run_ends_at_a_million_tokens() {
    let mut draft = Draft::new();
    let (start, end) = (draft.start("Start", 1_500_000), draft.node("End", finish()));
    draft.flow(start, end);
    let results = draft.results(Level::Time);
    assert_eq!((results.ended, length(&results)), (Some(Ended::Limit(Limit::Tokens)), 0.0));
    assert_eq!((results.processes[0].created, results.processes[0].completed), (1_000_000, 1_000_000));
    assert_eq!(notes(&results), ["The run ended after 1,000,000 tokens, the most it makes."]);
}

/// The model of the vector V41. With `before`, an activity that no flow reaches stands before Start, else behind the end events.
fn drawn_process(before: Option<bool>) -> (Draft, [NodeId; 5], [FlowId; 4]) {
    let mut draft = Draft::new();
    if before == Some(true) {
        draft.node("Extra", crate::models::work());
    }
    let start = draft.node("Start", crate::models::begin());
    let (a, x) = (draft.node("A", crate::models::work()), draft.node("X", exclusive()));
    let (e1, e2) = (draft.node("E1", finish()), draft.node("E2", finish()));
    if before == Some(false) {
        draft.node("Extra", crate::models::work());
    }
    let uniform = |min: f64, max: f64| Some(Timing { draw: Distribution::Uniform { min, max }, unit: TimeUnit::Minute });
    draft.data(start).arrivals = Some(5);
    draft.data(start).interval = uniform(0.0, 10.0);
    draft.data(a).time = uniform(10.0, 30.0);
    let into = draft.flow(start, a);
    let done = draft.flow(a, x);
    let first = draft.share(x, e1, 0.4);
    let second = draft.flow(x, e2);
    (draft, [start, a, x, e1, e2], [into, done, first, second])
}

#[test]
fn v41_the_draws_of_a_seeded_run_are_those_of_the_vector() {
    let (draft, [start, a, _, e1, e2], [into, done, first, second]) = drawn_process(None);
    let (results, moves) = draft.stepped(Level::Time, 1);
    let ticks_on = |flow: FlowId| moves.iter().filter(|step| step.flow == flow).map(|step| step.at.0).collect::<Vec<u64>>();
    // The arrivals leave Start at once.
    let arrivals = [0, 416_107_283, 999_167_387, 1_255_108_674, 1_738_833_059];
    assert_eq!(ticks_on(into), arrivals);
    let taken = [1_040_884_872, 1_618_929_132, 1_574_408_686, 1_026_943_546, 873_629_974];
    // The tokens come to X in the order 1, 2, 4, 3, 5.
    let order = [0, 1, 3, 2, 4];
    let ends: Vec<u64> = order.iter().map(|at| arrivals[*at] + taken[*at]).collect();
    assert_eq!(ticks_on(done), ends);
    // They take.
    assert_eq!((ticks_on(first), ticks_on(second)), (vec![ends[3]], vec![ends[0], ends[1], ends[2], ends[4]]));
    assert_eq!((counts(&results, e1).1, counts(&results, e2).1, results.at), (1, 4, Ticks(2_612_463_033)));
    assert_eq!(all(&results, [start, a]), [(5, 5), (5, 5)]);
    // An activity more at the end of the model's order changes nothing.
    let (at_end, ..) = drawn_process(Some(false));
    let (with_extra, more) = at_end.stepped(Level::Time, 1);
    assert_eq!(
        (with_extra.at, with_extra.flows, &with_extra.nodes[..5], more),
        (results.at, results.flows.clone(), &results.nodes[..], moves.clone())
    );
    // Before the others it gives them other streams.
    let (at_start, ..) = drawn_process(Some(true));
    assert_ne!(at_start.stepped(Level::Time, 1).1, moves);
    // The same data and seed give the same run again.
    assert_eq!(draft.stepped(Level::Time, 1_000), (results, moves));
}

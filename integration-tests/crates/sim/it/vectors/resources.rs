//! The vectors of resources: waits, utilisation, costs, alternatives and the warm-up.

use diacraft_sim::{Ended, How, Level, NodeId, ResourceId, Results, Run};

use super::{all, close, figures, times, waits};
use crate::models::{Draft, counts, finish, length, minutes, notes, parallel, process, sub_process, units};

/// The process of the vector V3: tokens at 0 and 1 for an activity of 60 that needs `need` units of R.
struct Clerk {
    draft: Draft,
    a: NodeId,
    end: NodeId,
    r: ResourceId,
}

fn v3(quantity: u32, need: u32) -> Clerk {
    let mut draft = Draft::new();
    let (start, a, end) = (draft.start("Start", 2), draft.task("A", 60.0), draft.node("End", finish()));
    draft.data(start).interval = Some(minutes(1.0));
    draft.chain(&[start, a, end]);
    let r = draft.resource("R", quantity);
    draft.needs(a, How::All, &[(r, need)]);
    Clerk { draft, a, end, r }
}

/// The same with the costs of the vector V4: fixed 10 and 0.1 a minute for R, and 3 for A.
fn v4() -> Clerk {
    let mut clerk = v3(1, 1);
    clerk.draft.scenario.resources[0].fixed_cost = 10.0;
    clerk.draft.scenario.resources[0].unit_cost = 0.1;
    clerk.draft.data(clerk.a).fixed_cost = Some(3.0);
    clerk
}

fn costs(results: &Results, resource: ResourceId) -> (f64, f64, f64) {
    let resource = &results.resources[resource.0 as usize];
    (resource.fixed_cost, resource.time_cost, resource.total_cost)
}

fn utilisation(results: &Results, resource: ResourceId) -> Option<f64> {
    results.resources[resource.0 as usize].utilization
}

#[test]
fn v3_two_tokens_for_one_resource_wait_by_the_order_of_their_coming() {
    let Clerk { draft, a, .. } = v3(1, 1);
    let results = draft.results(Level::Resources);
    assert_eq!(waits(&results, a), (2, 0.0, 59.0, 29.5, 59.0));
    assert!(close(results.nodes[a.0 as usize].wait.deviation / 60_000_000.0, 29.5));
    assert_eq!(times(&results, a), (2, 60.0, 119.0, 89.5, 179.0));
    let (_, least, most, ..) = figures(&results.processes[0].time);
    assert_eq!((least, most), (60.0, 119.0));
}

#[test]
fn v4_resources_and_activities_are_charged_as_in_the_example() {
    let Clerk { draft, a, r, .. } = v4();
    let results = draft.results(Level::Resources);
    assert_eq!((costs(&results, r), results.nodes[a.0 as usize].fixed_cost), ((20.0, 12.0, 32.0), 6.0));
}

#[test]
fn v8_the_duration_sets_the_length_and_so_the_use() {
    let rows = [
        (None, 120.0, 2, 2, 120, 1.0),
        (Some(240.0), 240.0, 2, 2, 120, 0.5),
        (Some(120.0), 120.0, 2, 2, 120, 1.0),
        (Some(90.0), 90.0, 1, 1, 90, 1.0),
        (Some(60.0), 60.0, 1, 1, 60, 1.0),
    ];
    for (duration, ends, completed, at_end, busy, use_of_r) in rows {
        let mut clerk = v3(1, 1);
        if let Some(duration) = duration {
            clerk.draft.lasts(duration);
        }
        let results = clerk.draft.results(Level::Resources);
        assert_eq!((length(&results), counts(&results, clerk.a).1, counts(&results, clerk.end).1), (ends, completed, at_end), "{duration:?}");
        assert_eq!((units(&results, clerk.r).1, utilisation(&results, clerk.r)), (busy, Some(use_of_r)), "{duration:?}");
        // With 60 the second token is started and waits.
        assert_eq!(counts(&results, clerk.a).0, 2, "{duration:?}");
    }
    let Clerk { draft, r, .. } = v3(2, 1);
    let results = draft.results(Level::Resources);
    assert_eq!((length(&results), units(&results, r)), (61.0, (2, 120, 122)));
    let used = utilisation(&results, r).unwrap();
    assert!(close(used, 120.0 / 122.0) && (used * 1_000.0).round() == 984.0, "{used}");
}

#[test]
fn v10_a_resource_of_quantity_zero_keeps_its_token_waiting() {
    let mut draft = Draft::new();
    let (start, a, end) = (draft.start("Start", 1), draft.task("A", 60.0), draft.node("End", finish()));
    draft.chain(&[start, a, end]);
    let r = draft.resource("R", 0);
    draft.needs(a, How::All, &[(r, 1)]);
    let results = draft.results(Level::Resources);
    assert_eq!((length(&results), counts(&results, a), utilisation(&results, r)), (0.0, (1, 0), None));
    assert_eq!(notes(&results), ["1 token waits at A for resources that never come free."]);
}

#[test]
fn v18_a_sub_process_entered_twice_at_once_shares_its_clerk() {
    let mut draft = Draft::new();
    let (start, p) = (draft.start("Start", 1), draft.node("P", parallel()));
    let (sub, end) = (draft.node("Sub", sub_process()), draft.node("End", finish()));
    draft.chain(&[start, p, sub, end]);
    draft.flow(p, sub);
    let inner = draft.inside(sub, "S", crate::models::begin());
    let (a, done) = (draft.task_inside(sub, "A", 10.0), draft.inside(sub, "E", finish()));
    draft.chain(&[inner, a, done]);
    let clerk = draft.resource("Clerk", 1);
    draft.needs(a, How::All, &[(clerk, 1)]);
    let results = draft.results(Level::Resources);
    assert_eq!((counts(&results, sub), times(&results, sub)), ((2, 2), (2, 10.0, 20.0, 15.0, 30.0)));
    assert_eq!((waits(&results, a), counts(&results, end)), ((2, 0.0, 10.0, 5.0, 10.0), (2, 2)));
    let outcome = &results.processes[0];
    assert_eq!((figures(&outcome.time).1, figures(&outcome.time).2, outcome.task_total), (20.0, 20.0, 30 * 60_000_000));
    assert_eq!(units(&results, clerk), (2, 20, 20));
}

#[test]
fn v21_two_activities_that_ask_at_one_instant_go_by_the_order_of_their_flows() {
    for a_first in [true, false] {
        let mut draft = Draft::new();
        let (start, p) = (draft.start("Start", 1), draft.node("P1", parallel()));
        draft.flow(start, p);
        let (a, b) = (draft.task("A", 10.0), draft.task("B", 20.0));
        let (join, end) = (draft.node("P2", parallel()), draft.node("End", finish()));
        for task in if a_first { [a, b] } else { [b, a] } {
            draft.flow(p, task);
        }
        draft.chain(&[a, join, end]);
        draft.flow(b, join);
        let clerk = draft.resource("Clerk", 1);
        draft.needs(a, How::All, &[(clerk, 1)]);
        draft.needs(b, How::All, &[(clerk, 1)]);
        let results = draft.results(Level::Resources);
        let wanted = if a_first { (0.0, 10.0) } else { (20.0, 0.0) };
        assert_eq!((waits(&results, a).1, waits(&results, b).1), wanted, "{a_first}");
        assert_eq!((length(&results), units(&results, clerk)), (30.0, (2, 30, 30)), "{a_first}");
    }
}

/// The three start events of the vectors, each with an activity of its own: X asks at 0, Y at 1 and Z at 2. Gives X, Y and Z.
fn queued(draft: &mut Draft, times: [f64; 3]) -> [NodeId; 3] {
    let end = draft.node("End", finish());
    [("X", times[0], 0.0), ("Y", times[1], 1.0), ("Z", times[2], 2.0)].map(|(name, time, delay)| {
        let start = draft.start(name, 1);
        let task = draft.task(name, time);
        if delay > 0.0 {
            let before = draft.task("Before", delay);
            draft.chain(&[start, before, task, end]);
        } else {
            draft.chain(&[start, task, end]);
        }
        task
    })
}

#[test]
fn v22_nobody_overtakes_who_stands_before_in_the_queue() {
    let mut draft = Draft::new();
    let [x, y, z] = queued(&mut draft, [10.0, 5.0, 1.0]);
    let clerk = draft.resource("Clerk", 2);
    for (node, quantity) in [(x, 1), (y, 2), (z, 1)] {
        draft.needs(node, How::All, &[(clerk, quantity)]);
    }
    let results = draft.results(Level::Resources);
    assert_eq!([x, y, z].map(|node| waits(&results, node).1), [0.0, 9.0, 13.0]);
    assert_eq!((length(&results), units(&results, clerk)), (16.0, (4, 21, 32)));
    let used = utilisation(&results, clerk).unwrap();
    assert!(close(used, 21.0 / 32.0) && (used * 1_000.0).round() == 656.0, "{used}");
}

#[test]
fn v23_all_of_several_resources_are_taken_at_once() {
    let mut draft = Draft::new();
    let [x, y, z] = queued(&mut draft, [10.0, 5.0, 3.0]);
    let (clerk, van) = (draft.resource("Clerk", 1), draft.resource("Van", 1));
    draft.needs(x, How::All, &[(van, 1)]);
    draft.needs(y, How::All, &[(clerk, 1), (van, 1)]);
    draft.needs(z, How::All, &[(clerk, 1)]);
    let results = draft.results(Level::Resources);
    assert_eq!([x, y, z].map(|node| waits(&results, node).1), [0.0, 9.0, 13.0]);
    assert_eq!((length(&results), units(&results, clerk), units(&results, van)), (18.0, (2, 8, 18), (2, 15, 18)));
    let (of_clerk, of_van) = (utilisation(&results, clerk).unwrap(), utilisation(&results, van).unwrap());
    assert!(close(of_clerk, 8.0 / 18.0) && close(of_van, 15.0 / 18.0), "{of_clerk} {of_van}");
}

#[test]
fn v24_any_of_several_resources_is_taken_and_one_that_cannot_be_met_is_passed_over() {
    let mut draft = Draft::new();
    let (start, w, end) = (draft.start("Start", 3), draft.task("W", 10.0), draft.node("End", finish()));
    draft.chain(&[start, w, end]);
    let (clerk, van) = (draft.resource("Clerk", 1), draft.resource("Van", 1));
    for (resource, fixed) in [(0, 5.0), (1, 2.0)] {
        draft.scenario.resources[resource].fixed_cost = fixed;
        draft.scenario.resources[resource].unit_cost = 0.1;
    }
    draft.needs(w, How::Any, &[(clerk, 1), (van, 1)]);
    let results = draft.results(Level::Resources);
    assert_eq!((waits(&results, w), length(&results)), ((3, 0.0, 10.0, 10.0 / 3.0, 10.0), 20.0));
    assert_eq!((units(&results, clerk), costs(&results, clerk)), ((2, 20, 20), (10.0, 2.0, 12.0)));
    assert_eq!((units(&results, van), costs(&results, van)), ((1, 10, 20), (2.0, 1.0, 3.0)));

    let mut draft = Draft::new();
    let (first, x, end) = (draft.start("S1", 2), draft.task("X", 10.0), draft.node("End", finish()));
    let (second, delay, y) = (draft.start("S2", 1), draft.task("Delay", 1.0), draft.task("Y", 5.0));
    draft.chain(&[first, x, end]);
    draft.chain(&[second, delay, y, end]);
    let (clerk, van) = (draft.resource("Clerk", 2), draft.resource("Van", 1));
    draft.needs(x, How::Any, &[(clerk, 3), (van, 1)]);
    draft.needs(y, How::All, &[(clerk, 1)]);
    let results = draft.results(Level::Resources);
    assert_eq!((waits(&results, x), waits(&results, y).2), ((2, 0.0, 10.0, 5.0, 10.0), 0.0));
    assert_eq!((length(&results), units(&results, clerk).1, units(&results, van).1), (20.0, 5, 20));
}

#[test]
fn v25_work_that_is_cut_off_keeps_its_costs() {
    let mut clerk = v4();
    clerk.draft.scenario.resources[0].quantity = 2;
    clerk.draft.needs(clerk.a, How::All, &[(clerk.r, 2)]);
    clerk.draft.lasts(90.0);
    let results = clerk.draft.results(Level::Resources);
    assert_eq!((counts(&results, clerk.a), waits(&results, clerk.a)), ((2, 1), (2, 0.0, 59.0, 29.5, 59.0)));
    assert_eq!((units(&results, clerk.r), costs(&results, clerk.r)), ((4, 180, 180), (40.0, 18.0, 58.0)));
    assert_eq!(results.nodes[clerk.a.0 as usize].fixed_cost, 6.0);
    assert_eq!(notes(&results), ["1 token was still in the process when the run ended."]);
}

#[test]
fn v34_a_run_ends_by_the_number_of_its_arrivals() {
    let mut draft = Draft::new();
    let (start, a, end) = (draft.start("Start", 3), draft.task("A", 25.0), draft.node("End", finish()));
    draft.data(start).interval = Some(minutes(10.0));
    draft.chain(&[start, a, end]);
    let clerk = draft.resource("Clerk", 1);
    draft.needs(a, How::All, &[(clerk, 1)]);
    let results = draft.results(Level::Time);
    assert_eq!((length(&results), times(&results, a)), (45.0, (3, 25.0, 25.0, 25.0, 75.0)));
    let results = draft.results(Level::Resources);
    assert_eq!((length(&results), waits(&results, a)), (75.0, (3, 0.0, 30.0, 15.0, 45.0)));
    assert_eq!((times(&results, a), units(&results, clerk)), ((3, 25.0, 55.0, 40.0, 120.0), (3, 75, 75)));
}

#[test]
fn v35_a_resource_is_free_when_the_work_that_was_made_first_ends() {
    let mut draft = Draft::new();
    let (s1, x, s2) = (draft.start("S1", 1), draft.task("X", 10.0), draft.start("S2", 2));
    let (q, end) = (draft.task("Q", 1.0), draft.node("End", finish()));
    draft.data(s2).interval = Some(minutes(10.0));
    let (clerk, van) = (draft.resource("Clerk", 1), draft.resource("Van", 1));
    draft.needs(x, How::All, &[(clerk, 1)]);
    draft.needs(q, How::Any, &[(clerk, 1), (van, 1)]);
    draft.chain(&[s1, x, end]);
    draft.chain(&[s2, q, end]);
    let results = draft.results(Level::Resources);
    assert_eq!((waits(&results, q), length(&results)), ((2, 0.0, 0.0, 0.0, 0.0), 11.0));
    assert_eq!((units(&results, clerk), units(&results, van)), ((2, 11, 11), (1, 1, 11)));
}

#[test]
fn v36_a_warm_up_in_the_middle_of_the_work_gives_the_figures_from_its_end_on() {
    let mut clerk = v4();
    clerk.draft.warms_up(30.0);
    let mut run: Run = clerk.draft.begun(Level::Resources).unwrap();
    while run.step(1_000).ended.is_none() {}
    let (progress, results) = (run.progress(), run.results());
    // What a window tells counts the whole run.
    assert_eq!((progress.created, progress.completed), (2, 2));
    assert_eq!((process(&results, 0), length(&results)), ((0, 2, 2), 120.0));
    assert_eq!((all(&results, [clerk.a, clerk.end]), times(&results, clerk.a)), ([(0, 2), (2, 2)], (2, 60.0, 119.0, 89.5, 179.0)));
    assert_eq!((waits(&results, clerk.a), results.nodes[clerk.a.0 as usize].fixed_cost), ((1, 59.0, 59.0, 59.0, 59.0), 3.0));
    assert_eq!((units(&results, clerk.r), costs(&results, clerk.r)), ((1, 90, 90), (10.0, 9.0, 19.0)));
}

#[test]
fn v39_the_first_level_has_no_clock_and_reads_no_warm_up() {
    let mut clerk = v4();
    clerk.draft.lasts(240.0);
    clerk.draft.warms_up(30.0);
    let results = clerk.draft.results(Level::Validation);
    assert_eq!((length(&results), results.ended), (0.0, Some(Ended::Done)));
    assert_eq!((process(&results, 0), all(&results, [clerk.a, clerk.end])), ((2, 2, 2), [(2, 2), (2, 2)]));
    assert!(results.resources.is_empty() && results.nodes[clerk.a.0 as usize].fixed_cost == 0.0);
}

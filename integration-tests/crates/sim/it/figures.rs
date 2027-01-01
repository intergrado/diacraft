//! The times, waits and costs of whole runs, from the vectors.

use diacraft_sim::{How, Level, NodeId, ResourceId, Spread, TimeUnit};

use crate::models::{Draft, begin, counts, finish, length, minutes, parallel, sub_process, units};

/// With the costs.
#[test]
fn two_tokens_for_one_clerk_give_the_times_waits_and_costs_of_the_example() {
    let (draft, work, _, _) = one_clerk();
    let results = draft.results(Level::Resources);
    let node = &results.nodes[work.0 as usize];
    assert_eq!((in_minutes(&node.time), in_minutes(&node.wait)), ((60.0, 119.0, 89.5, 179), (0.0, 59.0, 29.5, 59)));
    assert_eq!((node.wait.deviation / 60_000_000.0, node.fixed_cost), (29.5, 6.0));
    let used = &results.resources[0];
    assert_eq!((used.fixed_cost, used.time_cost, used.total_cost), (20.0, 12.0, 32.0));
    let process = &results.processes[0];
    assert_eq!((in_minutes(&process.time), process.task_total), ((60.0, 119.0, 89.5, 179), 179 * 60_000_000));
}

#[test]
fn a_warm_up_in_the_middle_of_the_work_gives_the_figures_from_its_end_on() {
    let (mut draft, work, end, clerk) = one_clerk();
    draft.warms_up(30.0);
    let mut run = draft.begun(Level::Resources).unwrap();
    while run.step(1_000).ended.is_none() {}
    let (progress, results) = (run.progress(), run.results());
    // What a window tells counts the whole run, and the results begin at the end of the warm-up.
    assert_eq!((progress.created, progress.completed), (2, 2));
    let process = &results.processes[0];
    assert_eq!((process.created, process.completed, length(&results)), (0, 2, 120.0));
    assert_eq!((counts(&results, work), counts(&results, end)), ((0, 2), (2, 2)));
    let node = &results.nodes[work.0 as usize];
    assert_eq!(
        (in_minutes(&node.time), in_minutes(&node.wait), node.wait.count, node.fixed_cost),
        ((60.0, 119.0, 89.5, 179), (59.0, 59.0, 59.0, 59), 1, 3.0)
    );
    let used = &results.resources[0];
    assert_eq!((units(&results, clerk), used.fixed_cost, used.time_cost), ((1, 90, 90), 10.0, 9.0));
}

#[test]
fn a_join_has_a_time_for_each_token_it_takes_and_none_of_it_is_work_of_the_process() {
    let mut draft = Draft::new();
    let (start, split) = (draft.start("Start", 2), draft.node("P1", parallel()));
    draft.data(start).interval = Some(minutes(4.0));
    draft.flow(start, split);
    let branches = [10.0, 30.0, 20.0].map(|time| draft.task("Branch", time));
    let (join, last, end) = (draft.node("P2", parallel()), draft.task("D", 5.0), draft.node("End", finish()));
    for branch in branches {
        draft.flow(split, branch);
        draft.flow(branch, join);
    }
    draft.chain(&[join, last, end]);
    let results = draft.results(Level::Time);
    let node = &results.nodes[join.0 as usize];
    assert_eq!((counts(&results, join), in_minutes(&node.time)), ((6, 6), (0.0, 20.0, 10.0, 60)));
    let process = &results.processes[0];
    assert_eq!((in_minutes(&process.time), process.task_total), ((35.0, 35.0, 35.0, 70), 130 * 60_000_000));
}

#[test]
fn the_time_of_a_sub_process_is_not_added_to_that_of_its_activities() {
    let mut draft = Draft::new();
    let (start, split) = (draft.start("Start", 1), draft.node("P", parallel()));
    let (sub, end) = (draft.node("Sub", sub_process()), draft.node("End", finish()));
    draft.chain(&[start, split, sub, end]);
    draft.flow(split, sub);
    let (entry, work, done) = (draft.inside(sub, "Inner", begin()), draft.task_inside(sub, "A", 10.0), draft.inside(sub, "Done", finish()));
    draft.chain(&[entry, work, done]);
    let clerk = draft.resource("Clerk", 1);
    draft.needs(work, How::All, &[(clerk, 1)]);
    let results = draft.results(Level::Resources);
    let time = |node: NodeId| in_minutes(&results.nodes[node.0 as usize].time);
    assert_eq!((time(sub), time(work)), ((10.0, 20.0, 15.0, 30), (10.0, 20.0, 15.0, 30)));
    assert_eq!(in_minutes(&results.nodes[work.0 as usize].wait), (0.0, 10.0, 5.0, 10));
    let process = &results.processes[0];
    assert_eq!((in_minutes(&process.time), process.task_total), ((20.0, 20.0, 20.0, 20), 30 * 60_000_000));
    assert_eq!((counts(&results, end), units(&results, clerk)), ((2, 2), (2, 20, 20)));
}

/// The process: tokens at 0 and 1 for an activity of 60 that one clerk does, with the costs. Gives the activity, the end event
/// and the clerk.
fn one_clerk() -> (Draft, NodeId, NodeId, ResourceId) {
    let mut draft = Draft::new();
    let (start, work, end) = (draft.start("Start", 2), draft.task("A", 60.0), draft.node("End", finish()));
    draft.data(start).interval = Some(minutes(1.0));
    draft.chain(&[start, work, end]);
    let clerk = draft.resource("R", 1);
    draft.scenario.resources[0].fixed_cost = 10.0;
    draft.scenario.resources[0].unit_cost = 0.1;
    draft.data(work).fixed_cost = Some(3.0);
    draft.needs(work, How::All, &[(clerk, 1)]);
    (draft, work, end, clerk)
}

/// The least, most and average of `spread` in minutes, and its total in whole minutes.
fn in_minutes(spread: &Spread) -> (f64, f64, f64, u128) {
    let [least, most] = [spread.least, spread.most].map(|time| time.in_unit(TimeUnit::Minute));
    (least, most, spread.average / 60_000_000.0, spread.total / 60_000_000)
}

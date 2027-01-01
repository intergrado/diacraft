//! The inclusive join. A test that names a vector holds what says of it, its times by the moves along the
//! flows.

use diacraft_sim::limits::MAX_EVENTS;
use diacraft_sim::{Distribution, Ended, FlowId, FlowRule, Kind, Level, NodeId, NoteKind, TimeUnit, Timing, Trigger};

use crate::models::{Draft, begin, counts, exclusive, finish, inclusive, length, link, minutes, notes, parallel, process, sub_process, times_on};

/// Start → I1 → A 10, B 30 and C 50 → I2 → End, with these flows out of I1. Gives I2, End, the flows into I2 and the one out of it.
fn three_branches(flows: [(FlowRule, Option<f64>); 3]) -> (Draft, NodeId, NodeId, [FlowId; 3], FlowId) {
    let mut draft = Draft::new();
    let (start, split) = (draft.start("Start", 1), draft.node("I1", inclusive()));
    draft.flow(start, split);
    let branches = [("A", 10.0), ("B", 30.0), ("C", 50.0)].map(|(name, time)| draft.task(name, time));
    let (join, end) = (draft.node("I2", inclusive()), draft.node("End", finish()));
    for (branch, (rule, share)) in branches.into_iter().zip(flows) {
        draft.ruled(split, branch, rule, share);
    }
    let into = branches.map(|branch| draft.flow(branch, join));
    let out = draft.flow(join, end);
    (draft, join, end, into, out)
}

/// The flows out of I1, which are taken, and when the last of them comes to I2 and I2 goes on.
#[test]
fn an_inclusive_join_waits_for_the_branches_that_were_taken_and_no_others() {
    use FlowRule::{Always, Default};
    let rows = [
        ([(Always, Some(1.0)), (Always, Some(1.0)), (Always, Some(0.0))], [true, true, false], 30.0),
        ([(Always, Some(0.0)), (Always, Some(0.0)), (Default, None)], [false, false, true], 50.0),
        ([(Always, Some(0.0)), (Always, Some(0.0)), (Always, Some(0.0))], [true, false, false], 10.0),
        ([(Always, Some(1.0)), (Always, Some(0.0)), (Default, Some(1.0))], [true, false, false], 10.0),
        ([(Always, Some(1.0)), (Always, Some(1.0)), (Always, Some(1.0))], [true, true, true], 50.0),
    ];
    for (flows, taken, ends) in rows {
        let (draft, join, end, into, out) = three_branches(flows);
        let (results, moves) = draft.played();
        let wanted: Vec<Vec<f64>> = taken.iter().zip([10.0, 30.0, 50.0]).map(|(taken, at)| if *taken { vec![at] } else { vec![] }).collect();
        assert_eq!(into.map(|flow| times_on(&moves, flow)).to_vec(), wanted, "{flows:?}");
        let tokens = u64::try_from(taken.iter().filter(|taken| **taken).count()).unwrap();
        assert_eq!((times_on(&moves, out), counts(&results, join), counts(&results, end)), (vec![ends], (tokens, tokens), (1, 1)));
        assert_eq!((process(&results, 0), length(&results), notes(&results)), ((1, 1, 1), ends, vec![]));
    }
}

#[test]
fn a_token_that_goes_elsewhere_in_the_end_holds_the_join_until_then() {
    let mut draft = Draft::new();
    let (start, split) = (draft.start("Start", 1), draft.node("I1", inclusive()));
    let (a, b, x) = (draft.task("A", 10.0), draft.task("B", 30.0), draft.node("X", exclusive()));
    let (join, e1, e2) = (draft.node("I2", inclusive()), draft.node("E1", finish()), draft.node("E2", finish()));
    draft.flow(start, split);
    draft.share(split, a, 1.0);
    draft.share(split, b, 1.0);
    let into = draft.flow(a, join);
    draft.flow(b, x);
    draft.share(x, join, 0.0);
    draft.flow(x, e2);
    let out = draft.flow(join, e1);
    let (results, moves) = draft.played();
    assert_eq!((times_on(&moves, into), times_on(&moves, out), length(&results)), (vec![10.0], vec![30.0], 30.0));
    assert_eq!((counts(&results, e1), counts(&results, e2), process(&results, 0)), ((1, 1), (1, 1), (1, 1, 2)));
    assert_eq!(notes(&results), ["1 token started in Orders and 2 reached an end event. A split may lack its join."]);
}

#[test]
fn a_token_that_lies_before_a_filled_flow_too_does_not_hold_the_join() {
    let mut draft = Draft::new();
    let (start, split, merge) = (draft.start("Start", 1), draft.node("P", parallel()), draft.node("M", exclusive()));
    let (b, x, join) = (draft.task("B", 30.0), draft.node("X", exclusive()), draft.node("I2", inclusive()));
    let end = draft.node("End", finish());
    draft.chain(&[start, split, merge]);
    draft.chain(&[split, b, x]);
    draft.share(x, join, 0.0);
    draft.flow(x, merge);
    let into = draft.flow(merge, join);
    let out = draft.flow(join, end);
    let (results, moves) = draft.played();
    assert_eq!((times_on(&moves, into), times_on(&moves, out)), (vec![0.0, 30.0], vec![0.0, 30.0]));
    assert_eq!((counts(&results, join), counts(&results, end), length(&results)), ((2, 2), (2, 2), 30.0));
}

/// The branch of 20 ends on an end event of its own. No path leads from it to the join, so the join goes on at 10.
#[test]
fn a_branch_that_never_comes_to_the_join_does_not_hold_it() {
    let mut draft = Draft::new();
    let (start, split, join) = (draft.start("Start", 1), draft.node("P", parallel()), draft.node("I2", inclusive()));
    let (a, b, c) = (draft.task("A", 5.0), draft.task("B", 10.0), draft.task("C", 20.0));
    let (end, early) = (draft.node("End", finish()), draft.node("Early", finish()));
    draft.chain(&[start, split, a, join]);
    draft.chain(&[split, b, join]);
    draft.chain(&[split, c, early]);
    let out = draft.flow(join, end);
    let (results, moves) = draft.played();
    assert_eq!((times_on(&moves, out), counts(&results, join), length(&results)), (vec![10.0], (2, 2), 20.0));
}

/// Half of the tokens go round the loop again, and as long as one does, it holds the join of its instance and of no other.
#[test]
fn a_loop_before_the_join_holds_it_until_the_token_has_left() {
    let looped = |arrivals: u32, seed: u64| {
        let mut draft = Draft::new();
        draft.scenario.seed = seed;
        let (start, split, join) = (draft.start("Start", arrivals), draft.node("P", parallel()), draft.node("I2", inclusive()));
        draft.data(start).interval = Some(minutes(1.0));
        let (a, x, b, end) = (draft.task("A", 4.0), draft.node("X", exclusive()), draft.task("B", 5.0), draft.node("End", finish()));
        draft.chain(&[start, split, a, x]);
        let back = draft.share(x, a, 0.5);
        let left = draft.flow(x, join);
        draft.chain(&[split, b, join]);
        let out = draft.flow(join, end);
        let (results, moves) = draft.played();
        assert_eq!((counts(&results, join).0, counts(&results, end)), (2 * u64::from(arrivals), (u64::from(arrivals), u64::from(arrivals))));
        [back, left, out].map(|flow| times_on(&moves, flow))
    };
    let mut rounds = 0;
    for seed in 1..=20 {
        let [back, left, out] = looped(1, seed);
        assert_eq!(out, [left[0].max(5.0)], "{seed}");
        rounds += back.len();
    }
    assert!(rounds > 5, "{rounds}");
    assert!(looped(300, 1)[0].len() > 100);
}

/// The branch splits into two that lead to the join by a flow each. It has three tokens to wait for.
#[test]
fn a_parallel_split_inside_a_branch_brings_both_its_tokens() {
    let mut draft = Draft::new();
    let (start, split) = (draft.start("Start", 1), draft.node("I1", inclusive()));
    let (inner, c, join) = (draft.node("P", parallel()), draft.task("C", 5.0), draft.node("I2", inclusive()));
    let (a, b, end) = (draft.task("A", 10.0), draft.task("B", 20.0), draft.node("End", finish()));
    draft.flow(start, split);
    draft.share(split, inner, 1.0);
    draft.share(split, c, 1.0);
    for task in [a, b] {
        draft.chain(&[inner, task, join]);
    }
    draft.chain(&[c, join]);
    let out = draft.flow(join, end);
    let (results, moves) = draft.played();
    assert_eq!((times_on(&moves, out), counts(&results, join), counts(&results, end)), (vec![20.0], (3, 3), (1, 1)));
}

/// The second join gets a branch from the first split too, which is there first.
#[test]
fn two_joins_one_after_the_other_go_on_once_each() {
    let mut draft = Draft::new();
    let (start, split) = (draft.start("Start", 1), draft.node("P", parallel()));
    let (first, second, end) = (draft.node("J1", inclusive()), draft.node("J2", inclusive()), draft.node("End", finish()));
    draft.flow(start, split);
    let [a, b, c, d] = [("A", 10.0), ("B", 20.0), ("C", 5.0), ("D", 7.0)].map(|(name, time)| draft.task(name, time));
    draft.chain(&[split, a, first]);
    draft.chain(&[split, b, first]);
    draft.chain(&[split, c, second]);
    let between = draft.flow(first, d);
    draft.chain(&[d, second]);
    let out = draft.flow(second, end);
    let (results, moves) = draft.played();
    assert_eq!((times_on(&moves, between), times_on(&moves, out), length(&results)), (vec![20.0], vec![27.0], 27.0));
    assert_eq!((counts(&results, first), counts(&results, second), counts(&results, end)), ((2, 2), (2, 2), (1, 1)));
}

/// Each has a token that lies before the empty flow of the other.
#[test]
fn two_joins_that_wait_for_each_other_wait_for_ever() {
    let mut draft = Draft::new();
    let (start, split) = (draft.start("Start", 1), draft.node("P", parallel()));
    let (first, second) = (draft.node("J1", inclusive()), draft.node("J2", inclusive()));
    let (x1, x2, end) = (draft.node("X1", exclusive()), draft.node("X2", exclusive()), draft.node("End", finish()));
    draft.chain(&[start, split, first, x1, second, x2, first]);
    draft.flow(split, second);
    draft.flow(x1, end);
    draft.flow(x2, end);
    let (results, _) = draft.played();
    assert_eq!((counts(&results, first), counts(&results, second), results.ended), ((1, 0), (1, 0), Some(Ended::Done)));
    let wanted = ["1 token waits at J1 for a branch that never comes.", "1 token waits at J2 for a branch that never comes."];
    assert_eq!((notes(&results), results.notes[0].kind), (wanted.to_vec(), NoteKind::WaitAtJoin));
}

/// A path goes out of the event on the edge of a sub-process and over a link, whether a token ever goes there or not. What is inside the
/// sub-process is not looked at, and its own join waits for its own instance.
#[test]
fn a_path_leads_out_of_an_edge_and_over_a_link() {
    let mut draft = Draft::new();
    let (start, split, join) = (draft.start("Start", 2), draft.node("P", parallel()), draft.node("I2", inclusive()));
    let (a, sub, end) = (draft.task("A", 5.0), draft.node("Sub", sub_process()), draft.node("End", finish()));
    draft.chain(&[start, split, a, join]);
    draft.chain(&[split, sub]);
    let (jump, land) = (draft.node("Jump", Kind::Throw(link("on"))), draft.node("Land", Kind::Catch(link("on"))));
    let (_, after) = draft.edge(sub, Trigger::Other, true);
    let edge = draft.last_flow();
    draft.model.flows[edge.0 as usize].to = jump;
    draft.flow(land, join);
    let out = draft.flow(join, end);
    let (inner, inside) = (draft.inside(sub, "S", begin()), draft.inside(sub, "I", inclusive()));
    for time in [10.0, 30.0] {
        let task = draft.task_inside(sub, "Inside", time);
        draft.chain(&[inner, task, inside]);
    }
    let (results, moves) = draft.played();
    // The token leaves the sub-process at 30 and ends there, for it has no other flow.
    assert_eq!((times_on(&moves, out), length(&results)), (vec![30.0, 30.0], 30.0));
    assert_eq!((counts(&results, inside), counts(&results, sub), counts(&results, after)), ((4, 4), (2, 2), (0, 0)));
}

/// Both joins wait for the one token that holds them, and go on in the order of the model when it ends.
#[test]
fn joins_that_are_free_at_once_go_on_in_the_order_of_the_model() {
    for later_first in [false, true] {
        let mut draft = Draft::new();
        let (start, split) = (draft.start("Start", 1), draft.node("P", parallel()));
        let joins = ["J1", "J2"].map(|name| draft.node(name, inclusive()));
        let (hold, x, end) = (draft.task("Hold", 9.0), draft.node("X", exclusive()), draft.node("End", finish()));
        draft.chain(&[start, split]);
        for join in if later_first { [joins[1], joins[0]] } else { joins } {
            draft.flow(split, join);
        }
        draft.chain(&[split, hold, x]);
        for join in joins {
            draft.share(x, join, 0.0);
        }
        draft.flow(x, end);
        let out = joins.map(|join| draft.flow(join, end));
        let (_, moves) = draft.played();
        let order: Vec<_> = moves.iter().filter(|step| out.contains(&step.flow)).map(|step| (step.at.in_unit(TimeUnit::Minute), step.flow)).collect();
        assert_eq!(order, [(9.0, out[0]), (9.0, out[1])]);
    }
}

/// Ten thousand tokens of one instance lie before the join on two branches of drawn times. Its asking takes under 2 % of the events that a run may
/// have, for it looks at the places where tokens are and not at each of them.
#[test]
fn ten_thousand_tokens_before_a_join_take_a_small_share_of_the_events() {
    let mut draft = Draft::new();
    let mut last = draft.start("Start", 1);
    for _ in 0..2 {
        let (split, merge) = (draft.node("P", parallel()), draft.node("M", exclusive()));
        draft.flow(last, split);
        for _ in 0..100 {
            draft.flow(split, merge);
        }
        last = merge;
    }
    let (join, end) = (draft.node("I2", inclusive()), draft.node("End", finish()));
    for _ in 0..2 {
        let task = draft.task("Branch", 0.0);
        draft.data(task).time = Some(Timing { draw: Distribution::Uniform { min: 1.0, max: 1_000.0 }, unit: TimeUnit::Minute });
        draft.chain(&[last, task, join]);
    }
    draft.flow(join, end);
    let mut run = draft.begun(Level::Time).unwrap();
    while run.step(1).ended.is_none() {}
    let (results, progress) = (run.results(), run.progress());
    assert_eq!((counts(&results, join), progress.ended), ((10_000, 10_000), Some(Ended::Done)));
    assert!(progress.events < MAX_EVENTS / 50, "{}", progress.events);
    assert_eq!(draft.results(Level::Time), results);
}

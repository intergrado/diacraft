use super::Book;
use crate::ids::Position as _;
use crate::test_support::{Draft, sub_process, task};
use crate::{
    Counts, Ended, FlowId, Gateway, Kind, Level, NodeId, NodeResult, ProcessId, ProcessResult, Results, Span, Spread, Ticks, TimeUnit, Trigger,
};

/// The process of a [`Draft`].
const ONE: ProcessId = ProcessId(0);

#[test]
fn tokens_are_counted_where_they_are() {
    let (draft, _, check, _) = Draft::sound();
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Time);
    let (process, now) = (ProcessId(0), Ticks::ZERO);
    book.created(process, now);
    book.created(process, now);
    book.went(FlowId(0), now);
    book.entered(check, now);
    book.entered(check, now);
    assert_eq!(book.counts(check), Counts { started: 2, completed: 0, waiting: 2 });
    book.started(check, now, Ticks::ZERO);
    book.left(check, now, Ticks::ZERO);
    assert_eq!(book.counts(check), Counts { started: 2, completed: 1, waiting: 1 });
    book.at_end(process, now);
    book.completed(process, now, Ticks::ZERO);
    assert_eq!(book.created_and_completed(), (2, 1));
    let results = book.results(Level::Time, Ticks(7), Some(Ended::Done), Vec::new(), Vec::new());
    assert_eq!((results.at, results.flows, results.processes[0].at_ends), (Ticks(7), vec![1, 0], 1));
    assert_eq!((results.nodes[1].started, results.nodes[1].completed), (2, 1));
    assert_eq!(book.counts(NodeId(99)), Counts::default());
}

#[test]
fn a_choice_between_two_tasks_gives_their_totals_and_a_join_adds_nothing_to_them() {
    let mut draft = Draft::new();
    let (first, short, long) = (draft.node("T1", task()), draft.node("T2", task()), draft.node("T3", task()));
    let join = draft.node("Join", Kind::Gateway(Gateway::Parallel));
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Time);
    // Four tokens at 0: each goes through T1, two of them then through T2 of 120 and two through T3 of 180.
    for (second, lasts) in [(short, 120), (short, 120), (long, 180), (long, 180)] {
        book.created(ONE, at(0));
        worked(&mut book, first, 0, 60);
        worked(&mut book, second, 60, 60 + lasts);
        book.completed(ONE, at(60 + lasts), at(60 + lasts));
    }
    let totals = |results: &Results| [first, short, long].map(|node| in_minutes(results.nodes[node.at()].time.total));
    let before = results(&book, 240);
    assert_eq!((totals(&before), in_minutes(before.processes[0].task_total)), ([240, 240, 360], 840));
    let time = before.processes[0].time;
    assert_eq!((time.least, time.most, time.average), (at(180), at(240), ticks(210.0)));
    // A join's waiting is a time of the join and no work of the process.
    book.entered(join, at(0));
    book.started(join, at(60), at(0));
    book.left(join, at(60), at(60));
    let after = results(&book, 240);
    assert_eq!((in_minutes(after.nodes[join.at()].time.total), in_minutes(after.processes[0].task_total)), (60, 840));
}

#[test]
fn two_tokens_for_one_clerk_give_waits_of_0_and_59() {
    let mut draft = Draft::new();
    let work = draft.node("A", task());
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Resources);
    waiting_example(&mut book, work);
    let results = results(&book, 120);
    let node = &results.nodes[work.at()];
    assert_eq!((node.started, node.completed), (2, 2));
    assert_eq!((node.time.least, node.time.most, in_minutes(node.time.total)), (at(60), at(119), 179));
    assert_eq!((node.wait.count, node.wait.least, node.wait.most, in_minutes(node.wait.total)), (2, at(0), at(59), 59));
    assert_eq!((node.wait.average, node.wait.deviation), (ticks(29.5), ticks(29.5)));
    let time = results.processes[0].time;
    assert_eq!((time.least, time.most, results.processes[0].created, results.processes[0].completed), (at(60), at(119), 2, 2));
}

#[test]
fn an_activity_costs_its_price_each_time_its_work_begins() {
    let mut draft = Draft::new();
    let work = draft.node("A", task());
    draft.data(work).fixed_cost = Some(3.0);
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Resources);
    waiting_example(&mut book, work);
    assert_eq!(results(&book, 120).nodes[work.at()].fixed_cost, 6.0);
}

#[test]
fn a_sub_process_costs_its_price_each_time_it_begins_and_an_event_costs_nothing() {
    let mut draft = Draft::new();
    let around = draft.node("Sub", sub_process());
    draft.inside(around, "A", task());
    let catch = draft.node("Wait", Kind::Catch(Trigger::Timer));
    draft.data(around).fixed_cost = Some(5.0);
    draft.data(catch).fixed_cost = Some(7.0);
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Resources);
    for node in [around, around, catch] {
        book.entered(node, at(0));
        book.started(node, at(0), at(0));
    }
    let results = results(&book, 1);
    assert_eq!((results.nodes[around.at()].fixed_cost, results.nodes[catch.at()].fixed_cost), (10.0, 0.0));
}

#[test]
fn only_an_activity_without_content_has_waits_for_resources() {
    let mut draft = Draft::new();
    let join = draft.node("Join", Kind::Gateway(Gateway::Parallel));
    let catch = draft.node("Wait", Kind::Catch(Trigger::Timer));
    let around = draft.node("Sub", sub_process());
    draft.inside(around, "Inner", task());
    let work = draft.node("A", task());
    let hollow = draft.node("Hollow", sub_process());
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Resources);
    let nodes = [join, catch, around, work, hollow];
    for node in nodes {
        book.entered(node, at(0));
        book.started(node, at(2), at(2));
        book.left(node, at(5), at(5));
    }
    let results = results(&book, 5);
    assert_eq!(nodes.map(|node| results.nodes[node.at()].wait.count), [0, 0, 0, 1, 1]);
}

#[test]
fn more_tokens_reach_an_end_than_arrived() {
    let mut draft = Draft::new();
    let end = draft.node("E", Kind::End(Trigger::None));
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Time);
    for _ in 0..10 {
        book.created(ONE, at(0));
        for _ in 0..2 {
            book.entered(end, at(0));
            book.started(end, at(0), at(0));
            book.at_end(ONE, at(0));
            book.left(end, at(0), at(0));
        }
        book.completed(ONE, at(0), at(0));
    }
    let results = results(&book, 0);
    let process = &results.processes[0];
    assert_eq!((process.created, process.at_ends, process.completed, results.nodes[end.at()].completed), (10, 20, 10, 20));
    assert_eq!((process.time.count, results.nodes[end.at()].time.count), (10, 20));
}

#[test]
fn a_token_still_inside_is_started_and_not_completed_and_has_no_time() {
    let mut draft = Draft::new();
    let work = draft.node("A", task());
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Time);
    for _ in 0..2 {
        book.created(ONE, at(0));
        book.entered(work, at(0));
        book.started(work, at(0), at(0));
    }
    book.left(work, at(10), at(10));
    book.completed(ONE, at(10), at(10));
    let results = results(&book, 10);
    let node = &results.nodes[work.at()];
    assert_eq!((node.started, node.completed, node.time.count, in_minutes(node.time.total)), (2, 1, 1, 10));
    assert_eq!((results.processes[0].created, results.processes[0].completed, results.processes[0].time.count), (2, 1, 1));
}

#[test]
fn a_sub_process_with_content_is_not_counted_twice_in_the_times_of_its_process() {
    let mut draft = Draft::new();
    let around = draft.node("Sub", sub_process());
    let inner = draft.inside(around, "A", task());
    // Without content it is an activity like any other.
    let hollow = draft.node("Hollow", sub_process());
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Time);
    book.entered(around, at(0));
    book.started(around, at(0), at(0));
    worked(&mut book, inner, 0, 10);
    book.left(around, at(10), at(10));
    worked(&mut book, hollow, 10, 15);
    let results = results(&book, 15);
    let totals = [around, inner, hollow].map(|node| in_minutes(results.nodes[node.at()].time.total));
    assert_eq!((totals, in_minutes(results.processes[0].task_total)), ([10, 10, 5], 15));
}

#[test]
fn waiting_counts_the_tokens_that_are_at_an_element_and_have_not_started_whatever_the_warm_up() {
    let mut draft = Draft::new();
    let choice = draft.node("Which?", Kind::Gateway(Gateway::Exclusive));
    let join = draft.node("Join", Kind::Gateway(Gateway::Parallel));
    let work = draft.node("A", task());
    warm(&mut draft);
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Resources);
    let waiting = |book: &Book| [choice, join, work].map(|node| book.counts(node).waiting);
    // All come before the warm-up is over: none counts as started, and each is there all the same.
    for node in [choice, join, work, join, work] {
        book.entered(node, at(0));
    }
    assert_eq!((waiting(&book), book.counts(work).started), ([1, 2, 2], 0));
    // `started` comes once for each token that waits no more, at every kind of element.
    book.started(choice, at(0), at(0));
    book.started(work, at(40), at(40));
    assert_eq!(waiting(&book), [0, 2, 1]);
    book.started(join, at(40), at(0));
    book.started(join, at(40), at(0));
    assert_eq!(waiting(&book), [0, 0, 1]);
}

#[test]
fn what_ends_before_the_warm_up_is_over_is_in_no_figure() {
    let (mut draft, _, check, _) = Draft::sound();
    warm(&mut draft);
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Resources);
    book.created(ONE, at(0));
    book.went(FlowId(0), at(0));
    worked(&mut book, check, 0, 20);
    book.at_end(ONE, at(20));
    book.completed(ONE, at(20), at(20));
    let results = results(&book, 29);
    assert_eq!(results.processes, [ProcessResult::default()]);
    assert_eq!(results.nodes, vec![NodeResult::default(); 3]);
    assert_eq!((results.flows, book.counts(check)), (vec![0, 0], Counts::default()));
    // How far the run has come is told of the whole of it.
    assert_eq!(book.created_and_completed(), (1, 1));
}

#[test]
fn what_comes_about_at_the_end_of_the_warm_up_counts() {
    let (mut draft, _, check, _) = Draft::sound();
    warm(&mut draft);
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Time);
    // A tick before the end of the warm-up is in it.
    let before = Ticks(at(30).0 - 1);
    book.created(ONE, before);
    book.entered(check, before);
    book.went(FlowId(1), before);
    book.created(ONE, at(30));
    book.went(FlowId(0), at(30));
    worked(&mut book, check, 30, 30);
    book.at_end(ONE, at(30));
    book.completed(ONE, at(30), at(0));
    let results = results(&book, 30);
    assert_eq!((results.processes[0].created, results.processes[0].at_ends, results.processes[0].completed), (1, 1, 1));
    assert_eq!((results.nodes[check.at()].started, results.nodes[check.at()].completed, results.flows.clone()), (1, 1, vec![1, 0]));
}

#[test]
fn a_warm_up_in_the_middle_of_the_work_counts_what_comes_about_from_its_end_on() {
    let mut draft = Draft::new();
    let work = draft.node("A", task());
    draft.data(work).fixed_cost = Some(3.0);
    warm(&mut draft);
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Resources);
    waiting_example(&mut book, work);
    let results = results(&book, 120);
    let (process, node) = (&results.processes[0], &results.nodes[work.at()]);
    assert_eq!((process.created, process.completed), (0, 2));
    assert_eq!((node.started, node.completed, node.time.least, node.time.most), (0, 2, at(60), at(119)));
    assert_eq!((node.wait.count, node.wait.most, node.fixed_cost), (1, at(59), 3.0));
}

#[test]
fn level_1_reads_no_warm_up() {
    let (mut draft, _, check, _) = Draft::sound();
    warm(&mut draft);
    let counted = |level| {
        let mut book = Book::new(&draft.model, &draft.scenario, level);
        book.created(ONE, at(0));
        worked(&mut book, check, 0, 0);
        let results = book.results(level, at(0), Some(Ended::Done), Vec::new(), Vec::new());
        (results.processes[0].created, results.nodes[check.at()].completed, results.nodes[check.at()].time == Spread::default())
    };
    assert_eq!((counted(Level::Time), counted(Level::Validation)), ((0, 0, true), (1, 1, true)));
}

/// `value` minutes after the start of the run.
fn at(value: u32) -> Ticks {
    Ticks::of(f64::from(value), TimeUnit::Minute)
}

/// `value` minutes in ticks, as an average is counted.
fn ticks(value: f64) -> f64 {
    value * 60_000_000.0
}

/// A sum of times in ticks as whole minutes.
fn in_minutes(total: u128) -> u128 {
    assert_eq!(total % 60_000_000, 0, "{total}");
    total / 60_000_000
}

/// The results of `book` at level 3, when the run has come to minute `end`.
fn results(book: &Book, end: u32) -> Results {
    book.results(Level::Resources, at(end), Some(Ended::Done), Vec::new(), Vec::new())
}

/// The calls of a run for a token that comes to `node` at minute `from`, starts at once and is done at minute `to`.
fn worked(book: &mut Book, node: NodeId, from: u32, to: u32) {
    book.entered(node, at(from));
    book.started(node, at(from), at(0));
    book.left(node, at(to), at(to - from));
}

/// The calls of a run: tokens at 0 and 1 for an activity of 60 that one clerk does.
fn waiting_example(book: &mut Book, work: NodeId) {
    book.created(ONE, at(0));
    book.entered(work, at(0));
    book.started(work, at(0), at(0));
    book.created(ONE, at(1));
    book.entered(work, at(1));
    book.left(work, at(60), at(60));
    book.completed(ONE, at(60), at(60));
    book.started(work, at(60), at(59));
    book.left(work, at(120), at(119));
    book.completed(ONE, at(120), at(119));
}

/// Gives the scenario a warm-up of 30 minutes.
fn warm(draft: &mut Draft) {
    draft.scenario.warm_up = Some(Span { value: 30.0, unit: TimeUnit::Minute });
}

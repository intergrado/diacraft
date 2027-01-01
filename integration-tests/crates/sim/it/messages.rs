//! Messages, signals and links: how tokens of different processes and different places find each other. A test that names a vector holds what
//! says of it, its times by the moves along the flows.

use diacraft_sim::limits::MAX_TOKENS;
use diacraft_sim::{Ended, FlowId, How, Kind, Level, Limit, NodeId, NoteKind, Place, ResourceId, Trigger};

use crate::models::{
    Draft, begin, counts, exclusive, finish, length, link, minutes, notes, parallel, process, receive, signal, sub_process, times_on, units, work,
};

/// Two pools: `Orders` asks and waits for its answer, and `Depot` works on each question and answers.
struct Pools {
    draft: Draft,
    start: NodeId,
    answer: NodeId,
    /// In the depot: the start event, the work and the end event that sends the answer.
    begins: NodeId,
    works: NodeId,
    done: NodeId,
    /// The flows into and out of `answer`.
    asked: FlowId,
    answered: FlowId,
    /// The flow out of `works`.
    worked: FlowId,
}

/// That many arrivals, one minute apart, and `time` minutes of work on each. An activity of `between` minutes may stand between question and answer.
fn pools(arrivals: u32, between: Option<f64>, time: f64) -> Pools {
    let mut draft = Draft::new();
    let (start, ask) = (draft.start("Start", arrivals), draft.node("Ask", Kind::Throw(Trigger::Message)));
    draft.data(start).interval = Some(minutes(1.0));
    draft.flow(start, ask);
    let last = between.map_or(ask, |time| {
        let task = draft.task("X", time);
        draft.flow(ask, task);
        task
    });
    let (answer, end) = (draft.node("Answer", Kind::Catch(Trigger::Message)), draft.node("E1", finish()));
    let (asked, answered) = (draft.flow(last, answer), draft.flow(answer, end));
    let depot = draft.pool("Depot");
    let (begins, works) = (draft.node_of(depot, "S2", Kind::Start(Trigger::Message)), draft.task_of(depot, "W", time));
    let done = draft.node_of(depot, "E2", Kind::End(Trigger::Message));
    draft.flow(begins, works);
    let worked = draft.flow(works, done);
    draft.message(ask, begins);
    draft.message(done, answer);
    Pools { draft, start, answer, begins, works, done, asked, answered, worked }
}

/// The work of the depot needs a clerk, and there is one.
fn with_a_clerk(pools: &mut Pools) -> ResourceId {
    let clerk = pools.draft.resource("Clerk", 1);
    pools.draft.needs(pools.works, How::All, &[(clerk, 1)]);
    clerk
}

#[test]
fn a_pool_waits_for_the_answer_of_another_one() {
    let mut two = pools(2, None, 30.0);
    let clerk = with_a_clerk(&mut two);
    let (results, moves) = two.draft.played();
    assert_eq!((times_on(&moves, two.asked), times_on(&moves, two.answered)), (vec![0.0, 1.0], vec![30.0, 60.0]));
    assert_eq!((times_on(&moves, two.worked), units(&results, clerk)), (vec![30.0, 60.0], (2, 60, 60)));
    assert_eq!((process(&results, 0), process(&results, 1), length(&results)), ((2, 2, 2), (2, 2, 2), 60.0));
    assert_eq!((counts(&results, two.answer), notes(&results)), ((2, 2), vec![]));
}

/// Its second part.
#[test]
fn an_answer_that_comes_before_its_token_waits_for_it() {
    let mut two = pools(2, Some(40.0), 30.0);
    with_a_clerk(&mut two);
    let (results, moves) = two.draft.played();
    assert_eq!((times_on(&moves, two.asked), times_on(&moves, two.answered)), (vec![40.0, 41.0], vec![40.0, 60.0]));
    assert_eq!((length(&results), notes(&results)), (60.0, vec![]));
}

#[test]
fn ten_orders_get_an_answer_each() {
    let mut ten = pools(10, None, 30.0);
    with_a_clerk(&mut ten);
    let (results, moves) = ten.draft.played();
    let wanted: Vec<f64> = (1..=10).map(|order| 30.0 * f64::from(order)).collect();
    assert_eq!((times_on(&moves, ten.answered), length(&results)), (wanted, 300.0));
    assert_eq!((process(&results, 0), process(&results, 1)), ((10, 10, 10), (10, 10, 10)));
}

/// The token of the first case has waited longest at `Answer`, and the first message is of the other case. That case is over with it, for
/// its token at the join waits for nothing else.
#[test]
fn an_answer_goes_to_the_token_of_its_own_case() {
    let mut draft = Draft::new();
    let (answer, merge) = (draft.node("Answer", Kind::Catch(Trigger::Message)), draft.node("M", exclusive()));
    let (join, end) = (draft.node("J", parallel()), draft.node("End", finish()));
    draft.chain(&[answer, join]);
    draft.chain(&[merge, join]);
    let ended = draft.flow(join, end);
    for (work, rest) in [(30.0, 50.0), (5.0, 0.0)] {
        let (start, split) = (draft.start("Start", 1), draft.node("P", parallel()));
        let (ask, slow) = (draft.node("Ask", Kind::Throw(Trigger::Message)), draft.task("Rest", rest));
        draft.chain(&[start, split, ask, answer]);
        draft.chain(&[split, slow, merge]);
        let depot = draft.pool("Depot");
        let (begins, works) = (draft.node_of(depot, "S", Kind::Start(Trigger::Message)), draft.task_of(depot, "W", work));
        let done = draft.node_of(depot, "E", Kind::End(Trigger::Message));
        draft.chain(&[begins, works, done]);
        draft.message(ask, begins);
        draft.message(done, answer);
    }
    let (results, moves) = draft.played();
    assert_eq!((times_on(&moves, ended), process(&results, 0)), (vec![5.0, 50.0], (2, 2, 2)));
}

/// Such a flow is there for the reader.
#[test]
fn a_message_flow_into_work_that_waits_for_none_changes_nothing() {
    let mut draft = Draft::new();
    let (start, a, b, end) = (draft.start("Start", 5), draft.task("A", 10.0), draft.task("B", 3.0), draft.node("End", finish()));
    draft.chain(&[start, a, b, end]);
    let sub = draft.node("Sub", sub_process());
    let inner = draft.inside(sub, "S", begin());
    draft.flow(a, sub);
    let ghost = draft.node("Ghost", Kind::Throw(Trigger::Message));
    let without = draft.played();
    // No token comes to the event that sends this one, so work that waited for it would never begin.
    draft.message(ghost, b);
    draft.message(start, a);
    draft.message(a, sub);
    draft.message(a, inner);
    draft.message(start, end);
    assert_eq!(draft.played(), without);
    assert_eq!(process(&without.0, 0), (5, 5, 5));
}

/// An arrival of its own is a new case, and a message begins an instance in the case of its sender.
#[test]
fn a_start_event_with_arrivals_and_a_sender_counts_both() {
    let mut two = pools(2, None, 30.0);
    two.draft.data(two.begins).arrivals = Some(3);
    let (results, moves) = two.draft.played();
    assert_eq!((process(&results, 0), process(&results, 1)), ((2, 2, 2), (5, 5, 5)));
    // The answers of the three that nobody asked for wake nobody.
    assert_eq!((times_on(&moves, two.answered), times_on(&moves, two.worked)), (vec![30.0, 31.0], vec![30.0, 30.0, 30.0, 30.0, 31.0]));
}

/// The time is that of the work alone, and a receive task that somebody sends to waits before it asks for its resources.
#[test]
fn a_receive_task_waits_for_its_message_before_it_asks_for_its_clerk() {
    let mut two = pools(1, None, 30.0);
    two.draft.model.nodes[two.answer.0 as usize].kind = receive();
    two.draft.data(two.answer).time = Some(minutes(4.0));
    let clerk = with_a_clerk(&mut two);
    two.draft.needs(two.answer, How::All, &[(clerk, 1)]);
    let (results, moves) = two.draft.played();
    assert_eq!((times_on(&moves, two.asked), times_on(&moves, two.answered)), (vec![0.0], vec![34.0]));
    assert_eq!((units(&results, clerk), counts(&results, two.answer)), ((2, 34, 34), (1, 1)));
    // Without a sender it starts at once, and waits for the clerk alone.
    two.draft.model.messages.truncate(1);
    let (results, moves) = two.draft.played();
    assert_eq!((times_on(&moves, two.answered), length(&results)), (vec![4.0], 34.0));
}

/// What waits for a message that nobody sends any more is told, and the time of an event with a sender is not used.
#[test]
fn a_token_whose_message_never_comes_is_told() {
    let mut two = pools(3, None, 30.0);
    two.draft.data(two.answer).time = Some(minutes(7.0));
    // The depot ends without an answer, and no token comes to the event that would send one.
    two.draft.model.nodes[two.done.0 as usize].kind = finish();
    let ghost = two.draft.node("Ghost", Kind::Throw(Trigger::Message));
    two.draft.model.messages[1].from = ghost;
    let (results, _) = two.draft.played();
    assert_eq!((counts(&results, two.answer), results.ended, length(&results)), ((3, 0), Some(Ended::Done), 32.0));
    assert_eq!(notes(&results), ["3 tokens wait at Answer for a message that never comes."]);
    assert_eq!((results.notes[0].at, results.notes[0].kind), (Place::Node(two.answer), NoteKind::WaitForMessage));
    two.draft.data(two.start).arrivals = Some(1);
    two.draft.model.nodes[two.answer.0 as usize].kind = receive();
    assert_eq!(notes(&two.draft.played().0), ["1 token waits at Answer for a message that never comes."]);
}

#[test]
fn two_pools_that_start_each_other_end_at_the_limit_of_tokens() {
    let mut draft = Draft::new();
    let other = draft.pool("Depot");
    let (start, end) = (draft.start("Start", 1), draft.node("Tell", Kind::End(Trigger::Message)));
    let (begins, back) = (draft.node_of(other, "S", Kind::Start(Trigger::Message)), draft.node_of(other, "E", Kind::End(Trigger::Message)));
    draft.flow(start, end);
    draft.flow(begins, back);
    draft.message(end, begins);
    draft.message(back, start);
    let results = draft.results(Level::Time);
    assert_eq!((results.ended, length(&results)), (Some(Ended::Limit(Limit::Tokens)), 0.0));
    assert_eq!((process(&results, 0).0, process(&results, 1).0), (MAX_TOKENS / 2, MAX_TOKENS / 2));
    assert_eq!(notes(&results), ["The run ended after 1,000,000 tokens, the most it makes."]);
    let mut run = draft.begun(Level::Time).unwrap();
    while run.step(1).ended.is_none() {}
    assert_eq!(run.results(), results);
}

#[test]
fn a_signal_wakes_everybody_who_waits_for_it_in_its_case() {
    let mut draft = Draft::new();
    let (start, split) = (draft.start("Start", 2), draft.node("P", parallel()));
    draft.data(start).interval = Some(minutes(1.0));
    let caught = [(); 2].map(|()| draft.node("C", Kind::Catch(signal("Go"))));
    let (x, end) = (draft.task("X", 5.0), draft.node("End", finish()));
    let go = draft.node("Go", Kind::End(signal("Go")));
    draft.flow(start, split);
    let ways = caught.map(|event| (draft.flow(split, event), draft.flow(event, end)));
    draft.chain(&[split, x, go]);
    let (results, moves) = draft.played();
    for (into, out) in ways {
        assert_eq!((times_on(&moves, into), times_on(&moves, out)), (vec![0.0, 1.0], vec![5.0, 6.0]));
    }
    assert_eq!((counts(&results, end), counts(&results, go), length(&results)), ((4, 4), (2, 2), 6.0));
    assert_eq!(notes(&results), ["2 tokens started in Orders and 6 reached an end event. A split may lack its join."]);
}

/// Two tokens of one case wait at the first event and both go on. At the second one nobody waits, and one signal is kept there: the first
/// token that comes takes it, and the other one waits for ever.
#[test]
fn a_signal_is_kept_once_where_nobody_waits() {
    let mut draft = Draft::new();
    let (start, split, merge) = (draft.start("Start", 1), draft.node("P", parallel()), draft.node("M", exclusive()));
    let (first, late) = (draft.node("First", Kind::Catch(signal("Go"))), draft.task("Late", 20.0));
    let (second, end) = (draft.node("Second", Kind::Catch(signal("Go"))), draft.node("End", finish()));
    let (x, go) = (draft.task("X", 5.0), draft.node("Go", Kind::Throw(signal("Go"))));
    draft.chain(&[start, split, merge, first]);
    draft.flow(split, merge);
    let woken = draft.flow(first, late);
    draft.chain(&[late, second]);
    let took = draft.flow(second, end);
    draft.chain(&[split, x, go]);
    let (results, moves) = draft.played();
    assert_eq!((times_on(&moves, woken), times_on(&moves, took)), (vec![5.0, 5.0], vec![25.0]));
    assert_eq!((counts(&results, second), notes(&results)), ((2, 1), vec!["1 token waits at Second for a message that never comes."]));
}

/// A signal begins an instance of every process that waits for it, after the messages of the event that throws it.
#[test]
fn a_signal_begins_a_process_in_each_pool_that_waits_for_it() {
    let mut draft = Draft::new();
    let (start, end) = (draft.start("Start", 2), draft.node("Done", Kind::End(signal("Sold"))));
    draft.flow(start, end);
    let begun = ["Depot", "Billing"].map(|name| {
        let pool = draft.pool(name);
        let (begins, done) = (draft.node_of(pool, "S", Kind::Start(signal("Sold"))), draft.node_of(pool, "E", finish()));
        draft.flow(begins, done)
    });
    let deaf = draft.pool("Deaf");
    draft.node_of(deaf, "S", Kind::Start(signal("sold")));
    let (results, moves) = draft.played();
    assert_eq!([0, 1, 2, 3].map(|at| process(&results, at)), [(2, 2, 2), (2, 2, 2), (2, 2, 2), (0, 0, 0)]);
    let order: Vec<_> = moves.iter().map(|step| step.flow).filter(|flow| begun.contains(flow)).collect();
    assert_eq!(order, [begun[0], begun[1], begun[0], begun[1]]);
}

#[test]
fn a_link_takes_a_token_to_the_other_end_of_it() {
    let mut draft = Draft::new();
    let (start, a, over) = (draft.start("Start", 1), draft.task("A", 5.0), draft.node("Over", Kind::Throw(link("2"))));
    let (here, b, end) = (draft.node("Here", Kind::Catch(link("2"))), draft.task("B", 7.0), draft.node("End", finish()));
    draft.chain(&[start, a, over]);
    draft.chain(&[here, b, end]);
    let (results, _) = draft.played();
    assert_eq!((length(&results), [over, here, b, end].map(|node| counts(&results, node))), (12.0, [(1, 1); 4]));
    assert_eq!((process(&results, 0), notes(&results)), ((1, 1, 1), vec![]));
}

/// The loop, drawn with a link.
#[test]
fn a_loop_by_a_link_ends_at_the_duration() {
    let mut draft = Draft::new();
    let (start, a, back) = (draft.start("Start", 1), draft.node("A", work()), draft.node("Back", Kind::Throw(link("again"))));
    let again = draft.wait("Again", link("again"), 10.0);
    draft.chain(&[start, a, back]);
    draft.flow(again, a);
    draft.lasts(35.0);
    let (results, _) = draft.played();
    assert_eq!((counts(&results, a), counts(&results, again), length(&results)), ((4, 4), (4, 3), 35.0));
    assert_eq!(notes(&results), ["1 token was still in the process when the run ended."]);
}

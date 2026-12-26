//! The race after an event gateway, and what comes first of two things at one instant. A test that names a vector holds what
//! says of it, its times by the moves along the flows.

use diacraft_sim::{FlowId, How, Kind, Level, NodeId, Trigger};

use crate::models::{Draft, counts, finish, first_event, length, minutes, notes, parallel, process, receive, signal, times_on, units};

/// `Orders` asks and waits at `G`: for ten minutes, or for the answer of `Depot`, which takes `time`. With `answer_first` its flow is the first one.
struct Waiting {
    draft: Draft,
    gateway: NodeId,
    answer: NodeId,
    /// The flows out of the event of ten minutes and out of the answer.
    late: FlowId,
    answered: FlowId,
}

fn waiting(time: f64, answer_first: bool) -> Waiting {
    let mut draft = Draft::new();
    let (start, ask, gateway) = (draft.start("Start", 1), draft.node("Ask", Kind::Throw(Trigger::Message)), draft.node("G", first_event()));
    let (timer, answer) = (draft.wait("Ten", Trigger::Timer, 10.0), draft.node("Answer", Kind::Catch(Trigger::Message)));
    let (e1, e2) = (draft.node("E1", finish()), draft.node("E2", finish()));
    draft.chain(&[start, ask, gateway]);
    for next in if answer_first { [answer, timer] } else { [timer, answer] } {
        draft.flow(gateway, next);
    }
    let (late, answered) = (draft.flow(timer, e1), draft.flow(answer, e2));
    let depot = draft.pool("Depot");
    let (begins, works) = (draft.node_of(depot, "S2", Kind::Start(Trigger::Message)), draft.task_of(depot, "W", time));
    let done = draft.node_of(depot, "E", Kind::End(Trigger::Message));
    draft.chain(&[begins, works, done]);
    draft.message(ask, begins);
    draft.message(done, answer);
    Waiting { draft, gateway, answer, late, answered }
}

#[test]
fn an_answer_that_comes_at_the_instant_of_its_deadline_is_in_time() {
    for answer_first in [false, true] {
        for (time, late, answered, ends) in [(4.0, vec![], vec![4.0], 4.0), (10.0, vec![], vec![10.0], 10.0), (20.0, vec![10.0], vec![], 20.0)] {
            let race = waiting(time, answer_first);
            let (results, moves) = race.draft.played();
            assert_eq!((times_on(&moves, race.late), times_on(&moves, race.answered)), (late, answered), "{time} {answer_first}");
            assert_eq!((counts(&results, race.gateway), length(&results)), ((1, 1), ends));
            let won = counts(&results, race.answer).0;
            assert_eq!((counts(&results, race.answer), won), ((won, won), u64::from(time <= 10.0)));
            // The late answer is of a case that is over, and changes nothing.
            assert_eq!((process(&results, 0), process(&results, 1), notes(&results)), ((1, 1, 1), (1, 1, 1), vec![]));
        }
    }
}

/// The token goes along the flow of the winner, which is a move like any other.
#[test]
fn the_way_from_the_gateway_belongs_to_the_event_that_won() {
    let race = waiting(4.0, false);
    let mut run = race.draft.begun(Level::Time).unwrap();
    run.keep_moves(10);
    while run.counts(race.answer).started == 0 {
        assert_eq!(run.step(1).ended, None);
    }
    // One event brought the token out of the gateway, to the answer and out of that.
    assert_eq!((run.counts(race.gateway).completed, run.counts(race.answer).completed, run.moves().len()), (1, 1, 2));
    assert_eq!(run.moves()[1].flow, race.answered);
}

/// At the first level nothing races, and later nothing does where one of the events has neither a sender nor a time.
#[test]
fn without_a_race_the_probabilities_choose_the_event() {
    for (level, second) in [(Level::Validation, Some(4.0)), (Level::Time, None)] {
        let mut draft = Draft::new();
        let (start, gateway) = (draft.start("Start", 10_000), draft.node("G", first_event()));
        let (ten, other) = (draft.wait("Ten", Trigger::Timer, 10.0), draft.node("Paid", Kind::Catch(Trigger::Other)));
        draft.data(other).time = second.map(minutes);
        let end = draft.node("End", finish());
        draft.flow(start, gateway);
        let (first, rest) = (draft.share(gateway, ten, 0.3), draft.flow(gateway, other));
        draft.chain(&[ten, end]);
        draft.chain(&[other, end]);
        let (one, whole) = (draft.stepped(level, 1), draft.stepped(level, 1_000_000));
        assert_eq!(one, whole);
        let taken = [first, rest].map(|flow| f64::from(u32::try_from(whole.0.flows[flow.0 as usize]).unwrap()));
        let error = (10_000.0_f64 * 0.3 * 0.7).sqrt();
        assert!((taken[0] - 3_000.0).abs() <= 5.0 * error && taken[0] + taken[1] == 10_000.0, "{taken:?}");
        // The event that is picked keeps its token for its time.
        assert_eq!(length(&whole.0), if level == Level::Time { 10.0 } else { 0.0 });
    }
}

/// Of two deadlines of one instant the first flow's wins, and the earlier one before both.
#[test]
fn the_first_deadline_wins_and_of_two_at_once_that_of_the_first_flow() {
    for (times, winner) in [([10.0, 10.0, 10.0], 0), ([10.0, 7.0, 7.0], 1), ([10.0, 7.0, 6.0], 2), ([0.0, 0.0, 3.0], 0)] {
        let mut draft = Draft::new();
        let (start, gateway, end) = (draft.start("Start", 3), draft.node("G", first_event()), draft.node("End", finish()));
        draft.flow(start, gateway);
        let flows = times.map(|time| {
            let event = draft.wait("Event", Trigger::Timer, time);
            draft.flow(event, end);
            draft.flow(gateway, event)
        });
        let (results, moves) = draft.played();
        let taken = flows.map(|flow| times_on(&moves, flow).len());
        let mut wanted = [0; 3];
        wanted[winner] = 3;
        assert_eq!((taken, length(&results)), (wanted, times[winner]), "{times:?}");
    }
}

/// It has its message, and goes on as any activity does. The timer that lost is withdrawn.
#[test]
fn a_receive_task_that_wins_asks_for_its_clerk_and_works() {
    let mut race = waiting(4.0, false);
    race.draft.model.nodes[race.answer.0 as usize].kind = receive();
    race.draft.data(race.answer).time = Some(minutes(5.0));
    let clerk = race.draft.resource("Clerk", 1);
    race.draft.needs(race.answer, How::All, &[(clerk, 1)]);
    // Somebody holds the clerk until 12.
    let (other, busy) = (race.draft.start("Other", 1), race.draft.task("Busy", 12.0));
    race.draft.flow(other, busy);
    race.draft.needs(busy, How::All, &[(clerk, 1)]);
    let (results, moves) = race.draft.played();
    assert_eq!((times_on(&moves, race.late), times_on(&moves, race.answered)), (vec![], vec![17.0]));
    assert_eq!((units(&results, clerk), counts(&results, race.answer)), ((2, 17, 17), (1, 1)));
}

/// The signals are there before the token. In the first row B's comes first, and A stands behind the first flow.
#[test]
fn what_is_kept_already_wins_at_once_by_the_first_flow_that_has_it() {
    for (thrown, winner) in [(&["B", "A"][..], 0), (&["B"], 1)] {
        let mut draft = Draft::new();
        let (start, split, slow) = (draft.start("Start", 1), draft.node("P", parallel()), draft.task("Slow", 8.0));
        let (gateway, end) = (draft.node("G", first_event()), draft.node("End", finish()));
        draft.chain(&[start, split, slow, gateway]);
        let flows = ["A", "B"].map(|name| {
            let event = draft.node(name, Kind::Catch(signal(name)));
            draft.flow(event, end);
            draft.flow(gateway, event)
        });
        // Each signal has a throwing event, or its catching one would have no sender. A token comes to those in `thrown`, in this order.
        let throws = ["A", "B"].map(|name| (name, draft.node("Throw", Kind::Throw(signal(name)))));
        for name in thrown {
            let (_, throw) = throws.iter().find(|(thrown, _)| thrown == name).unwrap();
            draft.flow(split, *throw);
        }
        let (results, moves) = draft.played();
        let mut wanted = [vec![], vec![]];
        wanted[winner] = vec![8.0];
        assert_eq!((flows.map(|flow| times_on(&moves, flow)), length(&results)), (wanted, 8.0), "{thrown:?}");
    }
}

/// The timer of ten wins, the answer comes at 20, and the token comes back to the gateway at 25.
#[test]
fn an_answer_that_lost_its_race_is_kept_for_the_next_token_of_the_case() {
    let mut race = waiting(20.0, false);
    let again = race.draft.task("Again", 15.0);
    let to = race.draft.model.flows[race.late.0 as usize].to;
    race.draft.model.flows[race.late.0 as usize].to = again;
    race.draft.flow(again, race.gateway);
    let (results, moves) = race.draft.played();
    assert_eq!((times_on(&moves, race.late), times_on(&moves, race.answered)), (vec![10.0], vec![25.0]));
    assert_eq!((counts(&results, race.gateway), counts(&results, to), length(&results)), ((2, 2), (0, 0), 25.0));
}

/// A token that came to the gateway first has waited longer than the one that stands at the event itself.
#[test]
fn a_message_goes_to_who_has_waited_longest_at_the_event_or_at_the_gateway_before_it() {
    for (at_gateway, at_event, winner) in [(1.0, 2.0, 0), (2.0, 1.0, 1)] {
        let mut draft = Draft::new();
        let (start, split, gateway) = (draft.start("Start", 1), draft.node("P", parallel()), draft.node("G", first_event()));
        let (answer, end) = (draft.node("Answer", Kind::Catch(Trigger::Message)), draft.node("End", finish()));
        let (a, b, c) = (draft.task("A", at_gateway), draft.task("B", at_event), draft.task("C", 5.0));
        let tell = draft.node("Tell", Kind::Throw(Trigger::Message));
        draft.chain(&[start, split, a, gateway]);
        let won = draft.flow(gateway, answer);
        draft.chain(&[split, b, answer]);
        draft.chain(&[split, c, tell]);
        draft.flow(answer, end);
        draft.message(tell, answer);
        let (results, moves) = draft.played();
        assert_eq!((times_on(&moves, won).len(), counts(&results, answer).1), (1 - winner, 1));
        let other = ["Answer", "G"][winner];
        assert_eq!(notes(&results), [format!("1 token waits at {other} for a message that never comes.")]);
    }
}

/// At 10 X's work ends and a second token sets out for Q. The end of the work was made first, so the clerk is free when Q asks.
#[test]
fn what_was_made_first_happens_first_at_one_instant() {
    let mut draft = Draft::new();
    let (s1, x, s2) = (draft.start("S1", 1), draft.task("X", 10.0), draft.start("S2", 2));
    let (q, end) = (draft.task("Q", 1.0), draft.node("End", finish()));
    draft.data(s2).interval = Some(minutes(10.0));
    let (clerk, van) = (draft.resource("Clerk", 1), draft.resource("Van", 1));
    draft.needs(x, How::All, &[(clerk, 1)]);
    draft.needs(q, How::Any, &[(clerk, 1), (van, 1)]);
    draft.chain(&[s1, x, end]);
    let into = draft.flow(s2, q);
    let out = draft.flow(q, end);
    let (results, moves) = draft.played();
    assert_eq!((times_on(&moves, into), times_on(&moves, out)), (vec![0.0, 10.0], vec![1.0, 11.0]));
    assert_eq!((units(&results, clerk), units(&results, van), length(&results)), ((2, 11, 11), (1, 1, 11), 11.0));
}

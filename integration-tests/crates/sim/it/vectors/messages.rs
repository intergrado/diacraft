//! The vectors of messages, races, signals and the seed.

use diacraft_sim::{How, Kind, Level, NodeId, Trigger};

use super::{figures, times};
use crate::models::{Draft, counts, exclusive, finish, first_event, length, minutes, notes, parallel, process, signal, times_on, units};

#[test]
fn v7_the_same_model_data_and_seed_give_the_same_results_and_another_seed_others() {
    let mut draft = Draft::new();
    let (start, x, end) = (draft.start("Start", 50), draft.node("X", exclusive()), draft.node("End", finish()));
    let (a, b) = (draft.task("A", 3.0), draft.task("B", 7.0));
    draft.data(start).interval = Some(minutes(2.0));
    draft.chain(&[start, x, a, end]);
    draft.chain(&[x, b, end]);
    let first = draft.stepped(Level::Time, 100);
    assert_eq!(draft.stepped(Level::Time, 100), first);
    draft.scenario.seed = 2;
    assert_ne!(draft.stepped(Level::Time, 100), first);
}

/// The two pools of the vectors: `Orders` asks, and `Depot` works on each question and answers. `between` is an activity between
/// question and answer.
fn asked_and_answered(arrivals: u32, between: Option<f64>, work: f64) -> (Draft, NodeId, NodeId) {
    let mut draft = Draft::new();
    let (start, ask) = (draft.start("Start", arrivals), draft.node("Ask", Kind::Throw(Trigger::Message)));
    draft.data(start).interval = Some(minutes(1.0));
    draft.flow(start, ask);
    let last = between.map_or(ask, |time| {
        let x = draft.task("X", time);
        draft.flow(ask, x);
        x
    });
    let (answer, e1) = (draft.node("Answer", Kind::Catch(Trigger::Message)), draft.node("E1", finish()));
    draft.chain(&[last, answer, e1]);
    let depot = draft.pool("Depot");
    let (begins, w) = (draft.node_of(depot, "S2", Kind::Start(Trigger::Message)), draft.task_of(depot, "W", work));
    let done = draft.node_of(depot, "E2", Kind::End(Trigger::Message));
    draft.chain(&[begins, w, done]);
    draft.message(ask, begins);
    draft.message(done, answer);
    (draft, answer, w)
}

#[test]
fn v29_an_answer_comes_back_to_the_token_that_asked() {
    let (mut draft, answer, w) = asked_and_answered(2, None, 30.0);
    let clerk = draft.resource("Clerk", 1);
    draft.needs(w, How::All, &[(clerk, 1)]);
    let results = draft.results(Level::Resources);
    assert_eq!(times(&results, answer), (2, 30.0, 59.0, 44.5, 89.0));
    assert_eq!(super::waits(&results, w), (2, 0.0, 29.0, 14.5, 29.0));
    for pool in &results.processes {
        assert_eq!((pool.created, pool.completed, figures(&pool.time)), (2, 2, (2, 30.0, 59.0, 44.5, 89.0)));
    }
    assert_eq!((length(&results), units(&results, clerk), notes(&results)), (60.0, (2, 60, 60), vec![]));

    let (mut draft, answer, w) = asked_and_answered(2, Some(40.0), 30.0);
    let clerk = draft.resource("Clerk", 1);
    draft.needs(w, How::All, &[(clerk, 1)]);
    let results = draft.results(Level::Resources);
    assert_eq!(times(&results, answer), (2, 0.0, 19.0, 9.5, 19.0));
    assert_eq!((figures(&results.processes[0].time), length(&results)), ((2, 40.0, 59.0, 49.5, 99.0), 60.0));
}

#[test]
fn v30_a_race_is_won_by_who_comes_first_whichever_flow_is_first() {
    for answer_first in [false, true] {
        for (work, e1_counts, e2_counts, gateway, ends) in [(4.0, 0, 1, 4.0, 4.0), (10.0, 0, 1, 10.0, 10.0), (20.0, 1, 0, 10.0, 20.0)] {
            let mut draft = Draft::new();
            let (start, ask, g) = (draft.start("Start", 1), draft.node("Ask", Kind::Throw(Trigger::Message)), draft.node("G", first_event()));
            let (timer, answer) = (draft.wait("Ten", Trigger::Timer, 10.0), draft.node("Answer", Kind::Catch(Trigger::Message)));
            let (e1, e2) = (draft.node("E1", finish()), draft.node("E2", finish()));
            draft.chain(&[start, ask, g]);
            for next in if answer_first { [answer, timer] } else { [timer, answer] } {
                draft.flow(g, next);
            }
            draft.flow(timer, e1);
            draft.flow(answer, e2);
            let depot = draft.pool("Depot");
            let (begins, w) = (draft.node_of(depot, "S2", Kind::Start(Trigger::Message)), draft.task_of(depot, "W", work));
            let done = draft.node_of(depot, "E", Kind::End(Trigger::Message));
            draft.chain(&[begins, w, done]);
            draft.message(ask, begins);
            draft.message(done, answer);
            let results = draft.results(Level::Time);
            let which = format!("{work} {answer_first}");
            assert_eq!((counts(&results, e1).0, counts(&results, e2).0), (e1_counts, e2_counts), "{which}");
            assert_eq!((times(&results, g), length(&results)), ((1, gateway, gateway, gateway, gateway), ends), "{which}");
            // Sales takes 10 and Depot 20: the late answer changes nothing.
            let sales = figures(&results.processes[0].time).1;
            assert_eq!((sales, figures(&results.processes[1].time).1), (gateway, work), "{which}");
            assert_eq!((process(&results, 0), process(&results, 1), notes(&results)), ((1, 1, 1), (1, 1, 1), vec![]), "{which}");
        }
    }
}

#[test]
fn v31_signals_stay_in_their_case() {
    let mut draft = Draft::new();
    let (start, p) = (draft.start("Start", 2), draft.node("P", parallel()));
    draft.data(start).interval = Some(minutes(1.0));
    let caught = [(); 2].map(|()| draft.node("C", Kind::Catch(signal("Go"))));
    let (x, end) = (draft.task("X", 5.0), draft.node("End", finish()));
    let go = draft.node("Go", Kind::End(signal("Go")));
    draft.flow(start, p);
    let ways = caught.map(|event| (draft.flow(p, event), draft.flow(event, end)));
    draft.chain(&[p, x, go]);
    let (results, moves) = draft.stepped(Level::Time, 100);
    for (into, out) in ways {
        assert_eq!((times_on(&moves, into), times_on(&moves, out)), (vec![0.0, 1.0], vec![5.0, 6.0]));
    }
    for event in caught {
        assert_eq!(times(&results, event), (2, 5.0, 5.0, 5.0, 10.0));
    }
    assert_eq!((counts(&results, end), counts(&results, go), length(&results)), ((4, 4), (2, 2), 6.0));
    assert_eq!(notes(&results), ["2 tokens started in Orders and 6 reached an end event. A split may lack its join."]);
}

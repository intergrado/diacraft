//! When a run ends, how it says so, and that nothing of it depends on how it is stepped.

use diacraft_sim::limits::{MAX_EVENTS, MAX_TOKENS};
use diacraft_sim::{Counts, Ended, FlowId, Level, Limit, NodeId, NotRun, NoteKind, Place, ProcessId, Ticks, Weight};

use crate::models::{
    Draft, begin, counts, endless, exclusive, finish, inclusive, length, minutes, notes, parallel, sub_process, times_on, two_orders, work,
};

#[test]
fn arrivals_without_a_number_go_on_until_the_duration_and_not_at_it() {
    let (mut draft, ..) = two_orders();
    draft.data(NodeId(0)).arrivals = None;
    draft.data(NodeId(0)).interval = Some(minutes(5.0));
    let Err(NotRun::Stopped(found)) = draft.begun(Level::Time) else { panic!("it is not stopped") };
    assert_eq!(found[0].weight, Weight::Stops);
    assert_eq!(found[0].words, "Start never stops. Give it a number of arrivals, or give the scenario a duration.");
    for (duration, wanted) in [(12.0, vec![0.0, 5.0, 10.0]), (10.0, vec![0.0, 5.0])] {
        draft.lasts(duration);
        let (results, moves) = draft.stepped(Level::Time, 100);
        assert_eq!((times_on(&moves, FlowId(0)), length(&results)), (wanted, duration));
        assert_eq!(results.ended, Some(Ended::Duration));
    }
}

#[test]
fn work_that_ends_at_the_duration_counts_and_none_begins_then() {
    let mut draft = Draft::new();
    let (start, a, b) = (draft.node("Start", begin()), draft.task("A", 10.0), draft.task("B", 5.0));
    let end = draft.node("End", finish());
    draft.data(start).interval = Some(minutes(10.0));
    draft.chain(&[start, a, b, end]);
    draft.lasts(20.0);
    let results = draft.results(Level::Time);
    assert_eq!([a, b, end].map(|node| counts(&results, node)), [(2, 2), (2, 1), (1, 1)]);
    assert_eq!((results.processes[0].created, results.processes[0].completed, length(&results)), (2, 1, 20.0));
    assert_eq!(notes(&results), ["1 token was still in the process when the run ended."]);
    assert_eq!((results.notes[0].at, results.notes[0].kind), (Place::Process(ProcessId(0)), NoteKind::Inside));
}

/// Its token still goes through gateways and sub-processes to the end event. Only work stops it, even work of no length.
#[test]
fn a_token_whose_work_ends_at_the_duration_goes_on_to_the_next_work() {
    let mut draft = Draft::new();
    let (start, a, x) = (draft.start("Start", 1), draft.task("A", 10.0), draft.node("X", exclusive()));
    let (sub, end) = (draft.node("Sub", sub_process()), draft.node("End", finish()));
    let (inner, done) = (draft.inside(sub, "S", begin()), draft.inside(sub, "E", finish()));
    draft.chain(&[start, a, x, sub, end]);
    draft.chain(&[inner, done]);
    draft.lasts(10.0);
    let results = draft.results(Level::Time);
    assert_eq!([a, x, sub, done, end].map(|node| counts(&results, node)), [(1, 1); 5]);
    assert_eq!((results.processes[0].completed, notes(&results)), (1, vec![]));

    let (mut draft, a, end) = two_orders();
    draft.data(NodeId(0)).arrivals = Some(1);
    let none = draft.task("None", 0.0);
    draft.model.flows[1].to = none;
    draft.flow(none, end);
    draft.lasts(60.0);
    let mut run = draft.begun(Level::Time).unwrap();
    while run.step(100).ended.is_none() {}
    assert_eq!(run.counts(a), Counts { started: 1, completed: 1, waiting: 0 });
    assert_eq!((run.counts(none), run.counts(end)), (Counts { started: 1, completed: 0, waiting: 1 }, Counts::default()));
}

/// The rows on how long a run lasts that need no resource.
#[test]
fn a_run_lasts_as_long_as_its_duration_or_until_nothing_is_left() {
    for (duration, wanted, completed) in [(None, 61.0, 2), (Some(240.0), 240.0, 2), (Some(61.0), 61.0, 2), (Some(60.0), 60.0, 1)] {
        let (mut draft, a, _) = two_orders();
        if let Some(duration) = duration {
            draft.lasts(duration);
        }
        let results = draft.results(Level::Time);
        assert_eq!((length(&results), counts(&results, a)), (wanted, (2, completed)), "{duration:?}");
        assert_eq!(results.ended, Some(if duration.is_some() { Ended::Duration } else { Ended::Done }));
        assert_eq!(notes(&results).len(), usize::from(completed == 1), "{duration:?}");
    }
}

/// Nothing was left to happen at 0, though the clock goes on to 30.
#[test]
fn a_run_that_ran_empty_before_its_duration_says_what_its_tokens_wait_for() {
    let mut draft = Draft::new();
    let (s1, s2, join) = (draft.start("S1", 1), draft.start("S2", 2), draft.node("", parallel()));
    draft.data(s2).interval = Some(minutes(30.0));
    draft.flow(s1, join);
    draft.flow(s2, join);
    draft.lasts(40.0);
    let results = draft.results(Level::Time);
    assert_eq!((length(&results), results.ended), (40.0, Some(Ended::Duration)));
    assert_eq!(notes(&results), ["3 tokens wait at a parallel gateway without a name for a branch that never comes."]);
    // An arrival was still to come at the duration, so the run did not run empty.
    draft.lasts(30.0);
    assert_eq!(notes(&draft.results(Level::Time)), ["2 tokens were still in the process when the run ended."]);
}

#[test]
fn the_first_level_has_no_clock() {
    let (mut draft, a, end) = two_orders();
    draft.lasts(240.0);
    draft.warms_up(30.0);
    let results = draft.results(Level::Validation);
    assert_eq!((length(&results), results.ended), (0.0, Some(Ended::Done)));
    assert_eq!((counts(&results, a), counts(&results, end)), ((2, 2), (2, 2)));
    assert_eq!((results.processes[0].created, results.processes[0].completed, notes(&results)), (2, 2, vec![]));
}

/// At the end of the warm-up itself what comes about counts.
#[test]
fn a_run_shorter_than_its_warm_up_says_so() {
    let (mut draft, ..) = two_orders();
    draft.warms_up(61.0);
    assert_eq!(notes(&draft.results(Level::Time)), Vec::<&str>::new());
    draft.warms_up(62.0);
    let results = draft.results(Level::Time);
    assert_eq!(notes(&results), ["The run ended before the warm-up was over. It has no figures."]);
    assert_eq!((results.notes[0].at, results.notes[0].kind), (Place::Model, NoteKind::BeforeWarmUp));
}

#[test]
fn a_stopped_run_ends_at_its_present_time() {
    let (draft, a, end) = two_orders();
    let mut run = draft.begun(Level::Time).unwrap();
    // The first arrival, its way to A, the second arrival and its way: the clock stands at 1.
    let progress = run.step(4);
    assert_eq!((progress.at, progress.events, progress.ended), (Ticks(60_000_000), 4, None));
    assert_eq!(run.results().notes, []);
    run.stop();
    let ended = run.step(1_000);
    assert_eq!((ended.at, ended.events, ended.ended), (Ticks(60_000_000), 4, Some(Ended::Stopped)));
    let results = run.results();
    assert_eq!((counts(&results, a), counts(&results, end)), ((2, 0), (0, 0)));
    assert_eq!(notes(&results), ["2 tokens were still in the process when the run ended."]);
}

/// A run that has ended stays as it ended.
#[test]
fn stopping_a_run_that_is_over_changes_nothing() {
    let (draft, ..) = two_orders();
    let mut run = draft.begun(Level::Time).unwrap();
    // It says that it is over in the step that does its last event.
    let events = run.step(1_000).events;
    let mut again = draft.begun(Level::Time).unwrap();
    assert_eq!(again.step(u32::try_from(events).unwrap()).ended, Some(Ended::Done));
    let results = run.results();
    run.stop();
    assert_eq!((run.progress().ended, run.results()), (Some(Ended::Done), results));
}

#[test]
fn a_run_ends_at_a_million_tokens() {
    let mut draft = Draft::new();
    let (start, end) = (draft.start("Start", 1_500_000), draft.node("End", finish()));
    draft.flow(start, end);
    let results = draft.results(Level::Time);
    assert_eq!((results.ended, length(&results)), (Some(Ended::Limit(Limit::Tokens)), 0.0));
    assert_eq!((results.processes[0].created, results.processes[0].completed), (MAX_TOKENS, MAX_TOKENS));
    assert_eq!(notes(&results), ["The run ended after 1,000,000 tokens, the most it makes."]);
    assert_eq!((results.notes[0].at, results.notes[0].kind), (Place::Model, NoteKind::Limit));
}

/// Its first row.
#[test]
fn an_endless_loop_ends_at_the_duration() {
    let (mut draft, a, end) = endless(10.0);
    draft.lasts(35.0);
    let results = draft.results(Level::Time);
    assert_eq!((counts(&results, a), counts(&results, end), length(&results)), ((4, 3), (0, 0), 35.0));
    assert_eq!(notes(&results), ["1 token was still in the process when the run ended."]);
}

/// The rows that end at the limit of time.
fn ends_after_100_years(time: f64, completed: u64) {
    let (draft, a, _) = endless(time);
    let results = draft.results(Level::Time);
    assert_eq!((results.ended, results.at), (Some(Ended::Limit(Limit::Time)), Ticks::MOST));
    assert_eq!(counts(&results, a), (completed + 1, completed));
    let wanted = ["1 token was still in the process when the run ended.", "The run ended after 100 years, the longest it lasts."];
    assert_eq!(notes(&results), wanted);
}

#[test]
fn an_endless_loop_with_a_time_ends_after_100_years() {
    ends_after_100_years(60.0, 875_999);
}

#[test]
#[ignore = "16 million events; the loop of 60 minutes shows the same with a sixth of them"]
fn an_endless_loop_of_ten_minutes_ends_after_100_years() {
    ends_after_100_years(10.0, 5_255_999);
}

/// Its last row.
#[test]
fn an_endless_loop_without_a_time_ends_at_the_limit_of_events() {
    let (draft, ..) = endless(0.0);
    let mut run = draft.begun(Level::Time).unwrap();
    while run.step(1_000_000).ended.is_none() {}
    let (progress, results) = (run.progress(), run.results());
    assert_eq!((progress.ended, progress.events, progress.at), (Some(Ended::Limit(Limit::Events)), MAX_EVENTS, Ticks::ZERO));
    let wanted = ["1 token was still in the process when the run ended.", "The run ended after 20,000,000 steps, the most it takes."];
    assert_eq!(notes(&results), wanted);
}

/// Splits, joins, a sub-process, a loop and choices, with tokens that come while others are still at work.
fn busy() -> Draft {
    let mut draft = Draft::new();
    let (start, again, split) = (draft.start("Start", 200), draft.node("Again", exclusive()), draft.node("Split", parallel()));
    draft.data(start).interval = Some(minutes(3.0));
    let (check, sub, join) = (draft.task("Check", 7.0), draft.node("Pack", sub_process()), draft.node("Join", parallel()));
    let (x, any, end) = (draft.node("X", exclusive()), draft.node("Any", inclusive()), draft.node("End", finish()));
    draft.chain(&[start, again, split, check, join, x, any, end]);
    draft.chain(&[split, sub, join]);
    draft.share(x, again, 0.3);
    draft.share(any, end, 0.6);
    draft.share(any, end, 0.2);
    let (fetch, wrap) = (draft.task_inside(sub, "Fetch", 4.0), draft.inside(sub, "Wrap", work()));
    draft.chain(&[fetch, wrap]);
    draft.lasts(500.0);
    draft
}

/// And the promise of `Run::step`.
#[test]
fn a_run_is_the_same_however_it_is_stepped() {
    let draft = busy();
    for level in [Level::Validation, Level::Time, Level::Resources] {
        let (results, moves) = draft.stepped(level, 1_000_000);
        assert!(moves.len() > 1_000, "{level:?}");
        for events in [1, 7, 1_000_000] {
            assert_eq!(draft.stepped(level, events), (results.clone(), moves.clone()), "{level:?} by {events}");
        }
    }
    let mut other = busy();
    other.scenario.seed = 2;
    assert_ne!(other.stepped(Level::Time, 100).1, draft.stepped(Level::Time, 100).1);
}

/// What set out on a flow came to its other end, but for what was under way.
#[test]
fn no_token_is_lost_between_two_elements() {
    let draft = busy();
    let results = draft.results(Level::Validation);
    for (at, node) in results.nodes.iter().enumerate().filter(|(at, _)| draft.model.nodes[*at].parent.is_none()) {
        let came = draft.model.flows.iter().zip(&results.flows).filter(|(flow, _)| flow.to.0 as usize == at).map(|(_, count)| count).sum::<u64>();
        assert_eq!((node.started, node.completed), if at == 0 { (200, 200) } else { (came, came) }, "{at}");
    }
}

#[test]
fn the_moves_are_those_of_the_last_step_and_the_newest() {
    let (draft, ..) = two_orders();
    let mut run = draft.begun(Level::Time).unwrap();
    run.step(4);
    assert_eq!(run.moves(), []);
    let mut run = draft.begun(Level::Time).unwrap();
    run.keep_moves(1);
    run.step(4);
    assert_eq!((run.moves().len(), run.moves()[0].at, run.moves()[0].flow), (1, Ticks(60_000_000), FlowId(0)));
    run.step(0);
    assert_eq!(run.moves(), []);
    run.step(1);
    assert_eq!((run.moves().len(), run.moves()[0].at, run.moves()[0].flow), (1, Ticks(3_600_000_000), FlowId(1)));
}

#[test]
fn a_run_tells_how_much_of_it_is_done() {
    let (mut draft, ..) = two_orders();
    let share = |draft: &Draft, events| draft.begun(Level::Time).unwrap().step(events).share;
    // The first token is at its end after its work and one way more.
    assert_eq!((share(&draft, 0), share(&draft, 6), share(&draft, 100)), (Some(0.0), Some(0.5), Some(1.0)));
    draft.lasts(240.0);
    assert_eq!((share(&draft, 5), share(&draft, 100)), (Some(0.25), Some(1.0)));
    draft.data(NodeId(0)).arrivals = None;
    draft.lasts(120.0);
    assert_eq!(share(&draft, 100_000), Some(1.0));
}

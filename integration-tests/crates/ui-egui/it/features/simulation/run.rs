//! A run in the view: the same numbers as the command's, held, stopped, and in portions that leave the window alive.

use std::time::Duration;

use diacraft_engine::simulation::{Level, Run, prepare};
use diacraft_testkit::fixtures::landscape_session;
use serde_json::{Value, json};

use super::{Process, act, element, events, is_live, notice, open_the_view, revision, state, to_the_end};
use crate::edit::text::editing::edit_window_on;
use crate::panes::panes::click_on;
use crate::support::{Rest, Window, run_command};

/// What the engine's own command says of a run of the drawing in the window.
fn answer(w: &mut Window, params: Value) -> Value {
    w.state_mut().execute("simulation.run", &params).unwrap()
}

/// The numbers that the window and the command both tell of a run.
fn numbers(told: &Value) -> [Value; 4] {
    ["ended", "events", "created", "completed"].map(|field| told[field].clone())
}

/// The results of a run of the page 1 made without the window, in words.
fn results_without_the_window(w: &Window) -> String {
    let prepared = prepare(w.state().session().document().unwrap(), 1, Some("S1"), Level::Resources).unwrap();
    let mut run = Run::new(prepared.model.clone(), prepared.scenario.clone(), Level::Resources).unwrap();
    while run.step(200_000).ended.is_none() {}
    format!("{:?}", run.results())
}

/// A process with 200 tokens, an hour of work and one clerk: enough events for many passes.
fn many_for_one_clerk() -> Process {
    let mut p = Process::one_clerk();
    let start = p.start;
    p.set(json!({"ids": [start], "arrivals": 200}));
    p
}

#[test]
fn a_run_in_the_view_comes_to_what_the_command_says() {
    let mut w = Process::one_clerk().in_the_view();
    let before = revision(&w);
    click_on(&mut w, "simulation.start");
    to_the_end(&mut w);
    let told = state(&w);
    assert_eq!(numbers(&told), numbers(&answer(&mut w, json!({}))));
    assert_eq!((&told["ended"], &told["created"], &told["completed"]), (&json!("done"), &json!(2), &json!(2)));
    assert_eq!(w.state().simulation_results_words().unwrap(), results_without_the_window(&w));
    let words = "Simulation finished: 2 tokens came in and 2 completed in 120 minutes.";
    assert_eq!((notice(&w).as_str(), w.state().simulation_status_words().as_str()), (words, words));
    assert_eq!(revision(&w), before, "a run writes nothing");
    assert!(is_live(&w, "simulation.start"), "another run can begin");
    assert!(!is_live(&w, "simulation.pause") && !is_live(&w, "simulation.stop"));
}

/// How the events are shared out among the passes changes no result.
#[test]
fn passes_of_one_event_and_of_two_thousand_come_to_the_same() {
    let mut told = Vec::new();
    for (events, times) in [(1, 1), (2_000, 1), (2_000, 50)] {
        let mut w = many_for_one_clerk().in_the_view();
        w.state_mut().set_simulation_portion(events, times);
        act(&mut w, "start");
        to_the_end(&mut w);
        assert_eq!(w.state().simulation_results_words().unwrap(), results_without_the_window(&w), "{events} events, {times} times");
        told.push(numbers(&state(&w)));
    }
    assert!(told.windows(2).all(|pair| pair[0] == pair[1]), "{told:?}");
    assert_eq!(told[0][0], "done");
}

#[test]
fn pause_holds_the_count_and_run_goes_on_from_it() {
    let mut w = many_for_one_clerk().in_the_view();
    w.state_mut().set_simulation_portion(10, 1);
    act(&mut w, "start");
    for _ in 0..5 {
        w.step();
    }
    let reached = events(&w);
    assert!(reached > 0);
    act(&mut w, "pause");
    let held = events(&w);
    for _ in 0..5 {
        w.step();
    }
    w.rest();
    let told = state(&w);
    assert_eq!((&told["events"], &told["paused"], &told["running"], &told["ended"]), (&json!(held), &json!(true), &json!(false), &Value::Null));
    assert!(w.state().simulation_status_words().starts_with("Paused · "), "{}", w.state().simulation_status_words());
    assert!(is_live(&w, "simulation.start") && is_live(&w, "simulation.stop") && !is_live(&w, "simulation.pause"));
    act(&mut w, "start");
    w.step();
    assert!(events(&w) > held);
    to_the_end(&mut w);
    assert_eq!(numbers(&state(&w)), numbers(&answer(&mut w, json!({}))), "the run that was held comes to the same");
}

/// A run that is stopped after so many events is the command's run of so many events.
#[test]
fn stop_ends_the_run_as_the_command_does_after_as_many_events() {
    let mut w = many_for_one_clerk().in_the_view();
    w.state_mut().set_simulation_portion(7, 1);
    act(&mut w, "start");
    for _ in 0..6 {
        w.step();
    }
    act(&mut w, "stop");
    w.rest();
    let told = state(&w);
    let reached = told["events"].as_u64().unwrap();
    assert_eq!((&told["ended"], &told["running"], &told["paused"]), (&json!("stopped"), &json!(false), &json!(false)));
    assert_eq!(numbers(&told), numbers(&answer(&mut w, json!({"events": reached}))));
    assert!(w.state().simulation_results_words().is_some(), "the results stand");
    assert!(notice(&w).starts_with("The simulation was stopped. "), "{}", notice(&w));
    let why = w.state_mut().execute("window.simulationRun", &json!({"action": "stop"})).unwrap_err().to_string();
    assert!(why.contains("No simulation runs."), "{why}");
    // Another run begins at the beginning.
    act(&mut w, "start");
    assert_eq!((events(&w), state(&w)["ended"].clone()), (0, Value::Null));
    act(&mut w, "stop");
}

/// The window stays alive in a large run: a pass takes a number of events that is bounded, whatever is left to do.
#[test]
fn a_pass_of_a_run_of_a_hundred_thousand_tokens_takes_a_bounded_number_of_events() {
    let mut w = Process::with_arrivals(100_000).in_the_view();
    let most = w.state().simulation_pass_limit();
    assert_eq!(most, 100_000);
    act(&mut w, "start");
    let (mut before, mut passes) = (0, 0);
    while state(&w)["running"] == true {
        w.step();
        let after = events(&w);
        assert!(after - before <= most, "{before} and then {after}");
        (before, passes) = (after, passes + 1);
        assert!(passes < 10_000, "the run does not end: {}", state(&w));
    }
    let told = state(&w);
    assert_eq!((&told["ended"], &told["created"], &told["completed"]), (&json!("done"), &json!(100_000), &json!(100_000)));
    assert!(passes >= 3, "the {before} events were worked through in {passes} passes");
    w.rest();
    assert_eq!(notice(&w), "Simulation finished: 100,000 tokens came in and 100,000 completed.");
}

/// The numbers of the status line are told a few times a second, and not in each frame.
#[test]
fn the_status_line_follows_a_few_times_a_second() {
    let mut w = many_for_one_clerk().in_the_view();
    w.state_mut().set_simulation_portion(20, 1);
    act(&mut w, "start");
    w.step();
    let first = w.state().simulation_status_words();
    assert!(first.starts_with("Running · ") && first.contains(" on the clock"), "{first}");
    w.step();
    w.step();
    assert_eq!(w.state().simulation_status_words(), first, "no time went by");
    w.advance(Duration::from_millis(250));
    w.step();
    let later = w.state().simulation_status_words();
    assert_ne!(later, first);
    act(&mut w, "stop");
}

/// An edit after a run marks it as old. An Undo is one, and it does not stop a run that goes on.
#[test]
fn an_undo_during_a_run_leaves_the_run_and_marks_it_as_old() {
    let words = "The drawing has changed since this run.";
    let mut w = many_for_one_clerk().in_the_view();
    w.state_mut().set_simulation_portion(10, 1);
    act(&mut w, "start");
    w.step();
    assert_eq!(state(&w)["old"], false);
    // The last step made the arrivals 200.
    w.state_mut().execute("edit.undo", &json!({})).unwrap();
    w.step();
    let told = state(&w);
    assert_eq!((&told["running"], &told["old"], &told["on"]), (&json!(true), &json!(true), &json!(true)));
    to_the_end(&mut w);
    assert_eq!((state(&w)["created"].clone(), state(&w)["old"].clone()), (json!(200), json!(true)));
    assert!(super::view::says(&w, words));
    act(&mut w, "start");
    to_the_end(&mut w);
    assert_eq!((state(&w)["created"].clone(), state(&w)["old"].clone()), (json!(2), json!(false)));
    assert!(!super::view::says(&w, words));
}

#[test]
fn the_end_at_the_duration_is_said() {
    let mut p = Process::one_clerk();
    super::run(&mut p.s, "simulation.scenario_set", json!({"scenario": "S1", "duration": 90}));
    let mut w = p.in_the_view();
    act(&mut w, "start");
    to_the_end(&mut w);
    assert_eq!(state(&w)["ended"], "duration");
    assert_eq!(notice(&w), "The simulation reached the end of its duration. 2 tokens came in and 1 completed in 90 minutes.");
}

#[test]
fn the_view_closed_during_a_run_stops_it() {
    let mut w = Process::with_arrivals(100_000).in_the_view();
    act(&mut w, "start");
    w.step();
    assert_eq!(state(&w)["running"], true);
    run_command(&mut w, "window.simulation", json!({"on": false}));
    let told = state(&w);
    assert_eq!((&told["on"], &told["running"], &told["events"]), (&json!(false), &json!(false), &json!(0)));
    assert_eq!(notice(&w), "The simulation was stopped.");
    assert!(element(&w, "simulation.status").is_none());
    open_the_view(&mut w);
    assert_eq!(w.state().simulation_status_words(), "Not run yet.");
}

/// The pane that is closed leaves the view on and its run under way.
#[test]
fn the_pane_closed_during_a_run_leaves_the_run() {
    let mut w = many_for_one_clerk().in_the_view();
    w.state_mut().set_simulation_portion(10, 1);
    act(&mut w, "start");
    w.state_mut().execute("window.pane", &json!({"pane": "simulation", "shown": false})).unwrap();
    w.step();
    let before = events(&w);
    w.step();
    assert!(events(&w) > before);
    to_the_end(&mut w);
    assert_eq!(state(&w)["ended"], "done");
    assert!(notice(&w).starts_with("Simulation finished: 200 tokens came in"), "{}", notice(&w));
}

#[test]
fn another_drawing_ends_the_view_and_its_run() {
    let mut w = Process::with_arrivals(100_000).in_the_view();
    act(&mut w, "start");
    w.step();
    assert_eq!(state(&w)["running"], true);
    w.state_mut().open_beside(landscape_session()).unwrap();
    w.rest();
    let told = state(&w);
    assert_eq!((&told["on"], &told["running"], &told["events"]), (&json!(false), &json!(false), &json!(0)));
    assert!(element(&w, "pane.simulation").is_none());
}

/// A new drawing in the place of this one forgets the scenario and the level that were chosen for it.
#[test]
fn a_new_drawing_ends_the_view_and_its_run() {
    let mut w = Process::with_arrivals(100_000).in_the_view();
    act(&mut w, "start");
    w.step();
    w.state_mut().execute("file.new", &json!({})).unwrap();
    w.rest();
    let told = state(&w);
    assert_eq!((&told["on"], &told["running"], &told["scenario"]), (&json!(false), &json!(false), &Value::Null));
}

/// An Undo can take the page of the view, and the view goes with it.
#[test]
fn an_undo_that_takes_the_page_ends_the_view_and_its_run() {
    let mut w = edit_window_on(Process::with_arrivals(3).s, super::SIZE);
    run_command(&mut w, "page.duplicate", json!({"id": 1}));
    let copy = w.state().session().document().unwrap().numbered_pages().map(|page| page.id).max().unwrap();
    run_command(&mut w, "page.select", json!({"id": copy}));
    open_the_view(&mut w);
    assert_eq!(state(&w)["page"], json!(copy));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!((state(&w)["on"].clone(), w.state().ui_panics()), (json!(false), 0));
    assert!(element(&w, "pane.simulation").is_none());
}

#[test]
fn a_call_without_an_action_or_with_another_word_is_refused() {
    let mut w = Process::with_arrivals(3).in_the_view();
    for params in [json!({}), json!({"action": "begin"}), json!({"action": 1})] {
        w.state_mut().execute("window.simulationRun", &params).unwrap_err();
    }
    assert_eq!(state(&w)["events"], 0);
}

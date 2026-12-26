//! The view, its pane, what the check found and the signs on the page.

use std::sync::Arc;

use diacraft_testkit::fixtures::landscape_session;
use egui::accesskit::{Live, Role, Toggled};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{By, NodeT, Queryable as _};
use serde_json::{Value, json};

use super::{Process, SIZE, TASK, act, element, events, is_live, open_the_view, revision, state};
use crate::edit::text::editing::{at, edit_window, edit_window_on, frame_of, key};
use crate::panes::panes::{click_on, undo};
use crate::support::{Rest, Window, elements_named, move_to, press, run_command};

/// How many rows of findings and how many signs the last frame drew.
fn drawn(w: &Window) -> (usize, usize) {
    (elements_named(w, "simulation.finding.").len(), elements_named(w, "simulation.mark.").len())
}

/// The names of the nodes of that role: a text's words are its value, which it has for a name.
fn labels(w: &Window, role: Role) -> Vec<String> {
    let nodes = w.query_all_by_role(role).map(|node| node.accesskit_node());
    nodes.filter_map(|node| if role == Role::Label { node.value() } else { node.label() }).collect()
}

fn steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// Whether a node of the accessibility tree has exactly these words as its label.
pub(super) fn says(w: &Window, words: &str) -> bool {
    w.query_all_by_label(words).next().is_some()
}

#[test]
fn the_tile_opens_the_view_and_closes_it_and_the_drawing_stays_as_it_was() {
    let mut w = edit_window_on(Process::with_arrivals(3).s, SIZE);
    let before = (revision(&w), steps(&w));
    let off = state(&w);
    assert_eq!((&off["on"], &off["page"], &off["scenario"], &off["stops"]), (&json!(false), &Value::Null, &Value::Null, &json!(0)));
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    for quiet in ["SimulationRun", "SimulationStop", "SimulationResults"] {
        assert!(!is_live(&w, &format!("ribbon.Process.{quiet}")), "{quiet} waits for the view");
    }
    press(&mut w, "ribbon.Process.SimulationView");
    w.rest();
    let on = state(&w);
    assert_eq!((&on["on"], &on["page"], &on["scenario"], &on["level"]), (&json!(true), &json!(1), &json!("S1"), &json!(1)));
    assert!(element(&w, "pane.simulation").is_some());
    let tile = w.get_by_role_and_label(Role::Button, "Simulation View").accesskit_node().toggled();
    assert_eq!(tile, Some(Toggled::True), "the tile stays pressed");
    assert!(is_live(&w, "ribbon.Process.SimulationRun") && is_live(&w, "ribbon.Process.SimulationResults"));
    press(&mut w, "ribbon.Process.SimulationView");
    w.rest();
    assert_eq!(state(&w), off);
    assert!(element(&w, "pane.simulation").is_none());
    assert_eq!((revision(&w), steps(&w)), before);
}

#[test]
fn every_field_of_the_state_is_there_with_the_view_off() {
    let w = edit_window(SIZE);
    let told = state(&w);
    for field in
        ["on", "page", "scenario", "level", "stops", "missing", "warns", "running", "paused", "events", "created", "completed", "ended", "old"]
    {
        assert!(told.get(field).is_some(), "{field}: {told}");
    }
}

/// A task without a time is told at the level that needs one: a row and a sign, and none once it has one.
#[test]
fn a_task_without_a_time_is_missing_one_at_the_second_level_alone() {
    let mut p = Process::with_arrivals(3);
    p.level(2);
    let task = p.task;
    let mut w = p.in_the_view();
    assert_eq!((state(&w)["missing"].clone(), state(&w)["stops"].clone(), drawn(&w)), (json!(1), json!(0), (1, 1)));
    assert!(element(&w, &format!("simulation.mark.{task}")).is_some());
    click_on(&mut w, "simulation.level.1");
    assert_eq!((state(&w)["level"].clone(), state(&w)["missing"].clone(), drawn(&w)), (json!(1), json!(0), (0, 0)));
    undo(&mut w);
    assert_eq!((state(&w)["level"].clone(), drawn(&w)), (json!(2), (1, 1)), "the level is a value of the scenario");
    run_command(&mut w, "simulation.set", json!({"ids": [task], "time": {"constant": 5.0, "unit": "min"}}));
    assert_eq!((state(&w)["missing"].clone(), drawn(&w)), (json!(0), (0, 0)));
}

#[test]
fn the_sign_stands_at_the_corner_of_its_shape_and_says_its_words() {
    let mut p = Process::with_arrivals(3);
    p.level(2);
    let task = p.task;
    let mut w = p.in_the_view();
    let sign = element(&w, &format!("simulation.mark.{task}")).unwrap();
    let (x, y, width, height) = frame_of(&w, task);
    let corner = at(&w, x + width, y + height);
    assert!((sign.center() - corner).length() < 2.0, "{sign:?} and {corner:?}");
    let named = |w: &Window, role: Role| labels(w, role).iter().filter(|label| label.starts_with("Missing: ")).count();
    assert_eq!(named(&w, Role::Image), 1);
    let before = named(&w, Role::Label);
    for _ in 0..3 {
        move_to(&mut w, sign.center());
    }
    for _ in 0..90 {
        w.step();
    }
    assert_eq!(named(&w, Role::Label), before + 1, "the tip of the sign says the words");
}

/// Enter and a click on a row show the page of the shape and select it.
#[test]
fn a_row_shows_the_page_and_selects_the_shape() {
    let mut p = Process::with_arrivals(3);
    p.level(2);
    let task = p.task;
    let mut w = p.in_the_view();
    let selection = |w: &Window| w.state().window_state()["selection"].clone();
    click_on(&mut w, "simulation.finding.0");
    assert_eq!(selection(&w), json!([task]));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(selection(&w), json!([task]), "the row clicked has the keyboard");
}

#[test]
fn a_process_without_arrivals_does_not_run_and_the_button_says_why() {
    let mut w = Process::drawn().in_the_view();
    let told = state(&w);
    assert_eq!((&told["stops"], &told["scenario"]), (&json!(1), &Value::Null), "{told}");
    assert!(!is_live(&w, "simulation.start"));
    let why = w.state_mut().execute("window.simulationRun", &json!({"action": "start"})).unwrap_err().to_string();
    assert!(why.contains("No token arrives. Give a start event its arrivals."), "{why}");
    assert!(says(&w, "This drawing has no scenario yet."));
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    assert!(!is_live(&w, "ribbon.Process.SimulationRun"), "the tile waits as the button does");
}

/// New Scenario makes one, at the level that was chosen while there was none.
#[test]
fn the_first_scenario_takes_over_the_level_chosen() {
    let mut w = Process::drawn().in_the_view();
    let before = revision(&w);
    click_on(&mut w, "simulation.level.3");
    assert_eq!((state(&w)["level"].clone(), revision(&w)), (json!(3), before), "a drawing without a scenario keeps no level");
    click_on(&mut w, "simulation.newScenario");
    let told = state(&w);
    assert_eq!((&told["scenario"], &told["level"]), (&json!("S1"), &json!(3)));
    assert!(element(&w, "simulation.newScenario").is_none());
    let kept = w.state_mut().execute("simulation.scenarios", &json!({})).unwrap();
    assert_eq!(kept["scenarios"][0]["level"], 3);
}

/// The levels are one stop of Tab, and the arrow keys go round them.
#[test]
fn the_arrow_keys_choose_the_level() {
    let mut w = Process::with_arrivals(3).in_the_view();
    click_on(&mut w, "simulation.level.1");
    let chosen = |w: &Window| state(w)["level"].as_u64().unwrap();
    for (pressed, level) in [(Key::ArrowDown, 2), (Key::ArrowRight, 3), (Key::ArrowDown, 1), (Key::ArrowUp, 3), (Key::ArrowLeft, 2)] {
        key(&mut w, pressed, Modifiers::NONE);
        assert_eq!(chosen(&w), level, "{pressed:?}");
    }
}

/// The name of what has the keyboard.
fn keyboard(w: &Window) -> String {
    let mut focused = w.query_all(By::new().predicate(|node| node.is_focused()));
    focused.next().and_then(|node| node.accesskit_node().label()).unwrap_or_default()
}

/// Tab goes from the level that is marked to Run, to the two paces and on to what was found, past the buttons that wait.
#[test]
fn tab_goes_through_the_pane() {
    let mut p = Process::with_arrivals(3);
    p.level(2);
    let mut w = p.in_the_view();
    click_on(&mut w, "simulation.level.2");
    let mut names = vec![keyboard(&w)];
    for held in [Modifiers::NONE; 4].into_iter().chain([Modifiers::SHIFT; 4]) {
        key(&mut w, Key::Tab, held);
        names.push(keyboard(&w));
    }
    assert!(names[4].starts_with("Missing: "), "{names:?}");
    names.remove(4);
    assert_eq!(names, ["Time analysis", "Run", "Fast", "Watch", "Watch", "Fast", "Run", "Time analysis"]);
}

#[test]
fn every_control_of_the_pane_has_a_name_and_a_role() {
    let mut p = Process::with_arrivals(3);
    p.level(2);
    let w = p.in_the_view();
    for (role, name) in [
        (Role::RadioButton, "Process validation"),
        (Role::RadioButton, "Time analysis"),
        (Role::RadioButton, "Resource analysis"),
        (Role::Button, "Run"),
        (Role::Button, "Pause"),
        (Role::Button, "Stop"),
    ] {
        assert!(w.query_all_by_role_and_label(role, name).next().is_some(), "{name}");
    }
    let marked: Vec<String> = w
        .query_all_by_role(Role::RadioButton)
        .filter(|node| node.accesskit_node().toggled() == Some(Toggled::True))
        .filter_map(|node| node.accesskit_node().label())
        .collect();
    assert_eq!(marked, ["Time analysis", "Fast"], "the level, and the pace a run begins with");
    assert_eq!(labels(&w, Role::Button).iter().filter(|label| label.starts_with("Missing: ")).count(), 1);
}

/// The words of the live region, which a screen reader says when they are other words than before.
fn told_aloud(w: &Window) -> Option<String> {
    let node = w.query_all(By::new().role(Role::Status)).find(|node| node.accesskit_node().author_id() == Some("simulation.status"))?;
    assert_eq!(node.accesskit_node().live(), Live::Polite, "it waits for what is being said");
    node.accesskit_node().label()
}

#[test]
fn a_screen_reader_hears_the_start_and_the_end_of_a_run_and_no_count() {
    let mut p = Process::with_arrivals(200);
    let task = p.task;
    p.set(json!({"ids": [task], "time": {"constant": 1.0, "unit": "min"}}));
    let mut w = p.in_the_view();
    w.state_mut().set_simulation_portion(50, 1);
    act(&mut w, "start");
    w.step();
    let at_the_start = told_aloud(&w);
    assert_eq!(at_the_start.as_deref(), Some("The simulation has started."));
    w.step();
    assert!(events(&w) > 0);
    assert_eq!(told_aloud(&w), at_the_start);
    // The pane closed, the words are still told.
    w.state_mut().execute("window.pane", &json!({"pane": "simulation", "shown": false})).unwrap();
    super::to_the_end(&mut w);
    assert_eq!(told_aloud(&w).as_deref(), Some("Simulation finished: 200 tokens came in and 200 completed."));
    assert_eq!(w.state().notice(), Some("Simulation finished: 200 tokens came in and 200 completed."));
}

/// The view stays with its page while another is shown, and can take that one.
#[test]
fn the_view_keeps_its_page_until_it_is_given_another() {
    let mut p = Process::with_arrivals(3);
    super::run(&mut p.s, "page.add", json!({"name": "Notes"}));
    let mut w = p.in_the_view();
    let first = state(&w)["page"].clone();
    let pages: Vec<u32> = w.state().session().document().unwrap().numbered_pages().map(|page| page.id).collect();
    let other = *pages.iter().find(|id| json!(id) != first).unwrap();
    run_command(&mut w, "page.select", json!({"id": other}));
    assert_eq!(state(&w)["page"], first);
    click_on(&mut w, "simulation.thisPage");
    assert_eq!(state(&w)["page"], json!(other));
    assert!(element(&w, "simulation.thisPage").is_none());
}

#[test]
fn presentation_mode_ends_the_view() {
    let mut w = Process::with_arrivals(3).in_the_view();
    run_command(&mut w, "window.presentation", json!({"on": true}));
    assert_eq!(state(&w)["on"], false);
}

/// The pane can be open without the view, and offers it.
#[test]
fn the_pane_without_the_view_offers_it() {
    let mut w = edit_window_on(Process::with_arrivals(3).s, SIZE);
    run_command(&mut w, "window.pane", json!({"pane": "simulation", "shown": true}));
    assert_eq!(state(&w)["on"], false);
    click_on(&mut w, "simulation.view");
    assert_eq!(state(&w)["on"], true);
}

/// The window reads the check once for each state of the drawing, and not for each frame.
#[test]
fn the_check_is_read_once_for_a_revision() {
    let mut w = Process::with_arrivals(3).in_the_view();
    let first = w.state().simulation_check_kept().unwrap();
    let is_the_first = |w: &Window| Arc::ptr_eq(&first, &w.state().simulation_check_kept().unwrap());
    let task = at(&w, TASK.0, TASK.1);
    move_to(&mut w, task);
    w.rest();
    assert!(is_the_first(&w));
    run_command(&mut w, "simulation.scenario_set", json!({"scenario": "S1", "level": 2}));
    assert!(!is_the_first(&w));
}

/// The tile of Run is that of Pause while a run goes on.
#[test]
fn the_tile_of_run_pauses_while_a_run_goes_on() {
    let mut w = Process::with_arrivals(100_000).in_the_view();
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    let named = |w: &Window, name: &'static str| w.query_all_by_role_and_label(Role::Button, name).count();
    // One in the pane, one in the ribbon.
    assert_eq!((named(&w, "Run"), named(&w, "Pause")), (2, 1));
    w.state_mut().set_simulation_portion(10, 1);
    act(&mut w, "start");
    w.step();
    assert_eq!((named(&w, "Run"), named(&w, "Pause")), (1, 2));
    press(&mut w, "ribbon.Process.SimulationRun");
    w.rest();
    assert_eq!((state(&w)["paused"].clone(), named(&w, "Run"), named(&w, "Pause")), (json!(true), 2, 1));
}

/// A check that finds hundreds of things shows the first 300 and says how many more there are.
#[test]
fn the_list_and_the_signs_end_at_three_hundred() {
    let mut s = landscape_session();
    for half in 0..2 {
        let drops: Vec<Value> = (0..155)
            .map(|at| {
                let (x, y) = (f64::from(at % 20) * 0.5 + 0.5, f64::from(at / 20 + half * 8) * 0.5 + 0.5);
                json!({"command": "shape.drop", "params": {"master": "bpmn.task", "stencil": "bpmn", "page": 1, "x": x, "y": y}})
            })
            .collect();
        super::run(&mut s, "command.batch", json!({"commands": drops}));
    }
    super::run(&mut s, "simulation.scenario_add", json!({}));
    super::run(&mut s, "simulation.scenario_set", json!({"scenario": "S1", "level": 2}));
    let mut w = edit_window_on(s, SIZE);
    open_the_view(&mut w);
    assert_eq!(state(&w)["missing"], 310, "each task lacks its time: {}", state(&w));
    let (rows, signs) = drawn(&w);
    assert_eq!(rows, 300);
    assert!((1..=300).contains(&signs), "{signs}");
    let found: u64 = ["stops", "missing", "warns"].iter().filter_map(|weight| state(&w)[*weight].as_u64()).sum();
    assert!(says(&w, &format!("And {} more.", found - 300)));
}

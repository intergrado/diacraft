//! The scenarios of a drawing in the view: the choice and its menu, the card of a scenario's settings and the table of the resources.

use diacraft_doc::{RawAttrs, RawElement, RawNode};
use egui::{Key, Modifiers, Rect};
use serde_json::{Value, json};

use super::view::says;
use super::{Process, SIZE, element, notice, state};
use crate::edit::text::editing::{edit_window_on, key, type_text};
use crate::files::saving::ctrl;
use crate::panes::panes::{click_on, type_in, undo};
use crate::support::{Rest, Window, run_command, scroll_bars};

/// Clicks `item` of the menu of the chosen scenario.
fn menu(w: &mut Window, item: &str) {
    click_on(w, "simulation.scenario.menu");
    click_on(w, &format!("simulation.scenario.{item}"));
}

/// Puts `text` in place of what the box `name` of the card holds. Enter would press OK, so none is typed.
fn fill(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    if text.is_empty() {
        key(w, Key::Backspace, Modifiers::NONE);
    } else {
        type_text(w, text);
    }
}

fn steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// What a command that only reads says.
fn ask(w: &mut Window, id: &str, params: Value) -> Value {
    w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"))
}

/// The scenarios of the drawing, by id and name.
fn scenarios(w: &mut Window) -> Vec<(String, String)> {
    let told = ask(w, "simulation.scenarios", json!({}));
    let of = |one: &Value| (one["scenario"].as_str().unwrap().to_owned(), one["name"].as_str().unwrap().to_owned());
    told["scenarios"].as_array().unwrap().iter().map(of).collect()
}

/// What the resource 1 has of `name` in `scenario`, with where that comes from.
fn clerk(w: &mut Window, scenario: &str, name: &str) -> Value {
    ask(w, "simulation.values", json!({"scenario": scenario, "resource": 1}))["values"][0][name].clone()
}

/// The id of the scenario that the pane shows.
fn chosen(w: &Window) -> Value {
    state(w)["scenario"].clone()
}

/// The part `scenarioSettings` of the window state.
fn card(w: &Window) -> Value {
    w.state().window_state()["scenarioSettings"].clone()
}

/// An element of a file's own XML.
fn el(name: &str, attributes: &[(&str, &str)], children: Vec<RawNode>) -> RawNode {
    RawNode::Element(RawElement { name: name.into(), attrs: RawAttrs::from_pairs(attributes.iter().copied()), children })
}

/// A drawing whose scenarios a file brought: Today, where the resource 1 is three, Tomorrow, which takes its values from Today, and the results of a run of Today.
fn of_a_file() -> Process {
    let mut p = Process::drawn();
    run_command_on(&mut p, "bpmn.resource_add", json!({"name": "Clerk"}));
    let three = el("bpsim:NumericParameter", &[("value", "3")], Vec::new());
    let quantity = el("bpsim:ResourceParameters", &[], vec![el("bpsim:Quantity", &[], vec![three])]);
    let today =
        el("bpsim:Scenario", &[("id", "S1"), ("name", "Today")], vec![el("bpsim:ElementParameters", &[("elementRef", "r1")], vec![quantity])]);
    let tomorrow = el("bpsim:Scenario", &[("id", "S2"), ("name", "Tomorrow"), ("inherits", "S1")], Vec::new());
    let results = el("bpsim:Scenario", &[("id", "S3"), ("name", "Run 1"), ("result", "S1")], Vec::new());
    let data = el("bpsim:BPSimData", &[("xmlns:bpsim", "http://www.bpsim.org/schemas/2.0")], vec![today, tomorrow, results]);
    p.s.edit("test: the scenarios of a file", |doc| {
        assert!(doc.set_diacraft_child_as_given("simulation", Some(vec![data])));
        Ok(())
    })
    .unwrap();
    p
}

fn run_command_on(p: &mut Process, id: &str, params: Value) {
    p.s.execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
}

#[test]
fn new_and_copy_make_scenarios_with_values_of_their_own_and_undo_of_a_copy_chooses_the_first_again() {
    let mut w = Process::one_clerk().in_the_view();
    menu(&mut w, "new");
    assert_eq!(chosen(&w), "S2");
    // A new scenario is at the first level, where the table is folded.
    click_on(&mut w, "simulation.resources.fold");
    type_in(&mut w, "simulation.resource.1.quantity", "2");
    assert_eq!(clerk(&mut w, "S2", "quantity"), json!({"value": 2, "from": "scenario"}));
    menu(&mut w, "copy");
    assert_eq!(chosen(&w), "S3");
    assert_eq!(clerk(&mut w, "S3", "quantity"), json!({"value": 2, "from": "scenario"}));
    type_in(&mut w, "simulation.resource.1.cost", "5");
    assert_eq!(clerk(&mut w, "S3", "cost"), json!({"value": 5.0, "from": "scenario"}));
    assert_eq!(clerk(&mut w, "S2", "cost")["from"], "default", "the first is unchanged");
    assert_eq!(clerk(&mut w, "S1", "quantity")["value"], 1, "a quantity of 2 in one scenario leaves the other at 1");
    undo(&mut w);
    undo(&mut w);
    assert_eq!(scenarios(&mut w).len(), 2);
    assert_eq!(chosen(&w), "S1", "the copy that is gone is chosen no more");
}

#[test]
fn delete_asks_only_for_a_scenario_that_holds_values_and_the_last_one_leaves_none() {
    let mut w = Process::one_clerk().in_the_view();
    menu(&mut w, "new");
    menu(&mut w, "delete");
    assert!(element(&w, "scenario_delete.ok").is_none(), "a scenario with no value goes at once");
    assert_eq!(scenarios(&mut w).len(), 1);
    let before = steps(&w);
    menu(&mut w, "delete");
    assert!(says(&w, "Delete Scenario 1 and its 5 values?"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!((scenarios(&mut w).len(), steps(&w)), (1, before));
    menu(&mut w, "delete");
    click_on(&mut w, "scenario_delete.ok");
    assert!(scenarios(&mut w).is_empty());
    assert!(says(&w, "This drawing has no scenario yet."));
    assert_eq!(chosen(&w), Value::Null);
    undo(&mut w);
    assert_eq!(scenarios(&mut w), [("S1".to_owned(), "Scenario 1".to_owned())]);
}

#[test]
fn a_name_that_is_taken_is_refused_under_its_box() {
    let mut w = Process::one_clerk().in_the_view();
    menu(&mut w, "new");
    menu(&mut w, "settings");
    fill(&mut w, "scenarioset.name", "scenario 1");
    let before = steps(&w);
    click_on(&mut w, "scenarioset.ok");
    let shown = card(&w);
    assert_eq!((&shown["error"], &shown["errorAt"]), (&json!("Another scenario is named Scenario 1."), &json!("name")));
    assert!(element(&w, "scenarioset.nameError").is_some());
    assert_eq!(steps(&w), before);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(card(&w), Value::Null);
}

#[test]
fn a_drawing_holds_sixty_four_scenarios_and_no_more() {
    let mut w = Process::one_clerk().in_the_view();
    for _ in 1..64 {
        ask(&mut w, "simulation.scenario_add", json!({}));
    }
    w.rest();
    assert_eq!(scenarios(&mut w).len(), 64);
    menu(&mut w, "new");
    assert_eq!((scenarios(&mut w).len(), notice(&w).as_str()), (64, "A drawing holds at most 64 scenarios."));
    menu(&mut w, "copy");
    assert_eq!(scenarios(&mut w).len(), 64);
}

#[test]
fn a_copy_of_a_scenario_that_inherits_shows_its_values_as_its_own() {
    let mut w = of_a_file().in_the_view();
    click_on(&mut w, "simulation.scenario");
    click_on(&mut w, "simulation.scenario.pick.S2");
    // The level of a scenario is its own, so the table is unfolded by taking the third.
    click_on(&mut w, "simulation.level.3");
    assert_eq!(clerk(&mut w, "S2", "quantity"), json!({"value": 3, "from": "inherited"}));
    assert!(says(&w, "Clerk, Quantity: 3, inherited"));
    menu(&mut w, "copy");
    let copy = chosen(&w).as_str().unwrap().to_owned();
    assert_eq!(clerk(&mut w, &copy, "quantity"), json!({"value": 3, "from": "scenario"}));
    assert_eq!(ask(&mut w, "simulation.scenario", json!({"scenario": copy}))["inherits"], Value::Null);
}

#[test]
fn the_results_of_a_file_are_listed_quietly_and_their_card_does_not_open() {
    let mut w = of_a_file().in_the_view();
    click_on(&mut w, "simulation.scenario");
    assert!(says(&w, "Results of Today"));
    assert!(!w.state().element("simulation.scenario.results.0").unwrap().enabled);
    key(&mut w, Key::Escape, Modifiers::NONE);
    for id in ["S3", "S9"] {
        assert!(w.state_mut().execute("window.scenarioSettings", &json!({"scenario": id})).is_err(), "{id}");
        assert_eq!(card(&w), Value::Null);
    }
}

#[test]
fn every_box_of_the_card_is_written_in_one_step_and_read_back() {
    let mut w = Process::one_clerk().in_the_view();
    let before = steps(&w);
    menu(&mut w, "settings");
    click_on(&mut w, "scenarioset.ok");
    assert_eq!((card(&w), steps(&w)), (Value::Null, before), "OK with nothing changed makes no step");
    menu(&mut w, "settings");
    let boxes = [
        ("name", "With a second clerk"),
        ("description", "Two of them"),
        ("author", "Ana"),
        ("version", "2"),
        ("startDate", "2026-03-04"),
        ("startTime", "08:30"),
        ("duration", "8"),
        ("warmUp", "30"),
        ("currency", "eur"),
        ("seed", "7"),
        ("replications", "30"),
    ];
    for (name, text) in boxes {
        fill(&mut w, &format!("scenarioset.{name}"), text);
    }
    click_on(&mut w, "scenarioset.durationUnit");
    click_on(&mut w, "scenarioset.durationUnit.hour");
    click_on(&mut w, "scenarioset.ok");
    assert_eq!((card(&w), steps(&w)), (Value::Null, before + 1));
    let told = ask(&mut w, "simulation.scenario", json!({"scenario": "S1"}));
    let texts = ["name", "description", "author", "version", "start", "currency"].map(|field| told[field].clone());
    let written = ["With a second clerk", "Two of them", "Ana", "2", "2026-03-04T08:30:00Z", "EUR"].map(Value::from);
    assert_eq!(texts, written);
    assert_eq!((&told["duration"], &told["warm_up"]), (&json!({"constant": 8.0, "unit": "hour"}), &json!({"constant": 30.0, "unit": "min"})));
    assert_eq!((&told["seed"], &told["replications"]), (&json!(7), &json!(30)));
    menu(&mut w, "settings");
    let shown = card(&w);
    assert_eq!((&shown["startDate"], &shown["startTime"]), (&json!("2026-03-04"), &json!("08:30")));
    assert_eq!((&shown["duration"], &shown["warmUp"]), (&json!({"number": "8", "unit": "hour"}), &json!({"number": "30", "unit": "min"})));
    assert_eq!((&shown["name"], &shown["seed"]), (&json!("With a second clerk"), &json!("7")));
}

#[test]
fn a_duration_of_zero_and_a_warm_up_as_long_as_the_duration_are_refused_under_their_boxes() {
    let mut w = Process::one_clerk().in_the_view();
    let before = steps(&w);
    menu(&mut w, "settings");
    fill(&mut w, "scenarioset.duration", "0");
    click_on(&mut w, "scenarioset.ok");
    assert_eq!(card(&w)["errorAt"], "duration");
    assert!(element(&w, "scenarioset.durationError").is_some());
    fill(&mut w, "scenarioset.duration", "30");
    fill(&mut w, "scenarioset.warmUp", "30");
    click_on(&mut w, "scenarioset.ok");
    let shown = card(&w);
    assert_eq!((&shown["errorAt"], &shown["error"]), (&json!("warmUp"), &json!("The warm-up is as long as the run.")));
    assert!(element(&w, "scenarioset.warmUpError").is_some());
    assert_eq!(steps(&w), before);
}

#[test]
fn a_new_seed_is_a_new_number_from_the_window_and_the_picker_writes_the_start() {
    let mut w = Process::one_clerk().in_the_view();
    menu(&mut w, "settings");
    assert_eq!(card(&w)["seed"], "1");
    click_on(&mut w, "scenarioset.newSeed");
    let seed: i64 = card(&w)["seed"].as_str().unwrap().parse().unwrap();
    assert!((2..=999_999_999).contains(&seed), "{seed}");
    click_on(&mut w, "scenarioset.startPick");
    // A day of the sixth week of the month on view, which every calendar can give.
    click_on(&mut w, "datepicker.day.40");
    assert_eq!(card(&w)["startDate"].as_str().unwrap().len(), "2026-03-04".len());
}

#[test]
fn minutes_become_hours_with_sixty_times_the_cost_and_one_undo_gives_the_old_one() {
    let mut p = Process::one_clerk();
    p.set(json!({"resource": 1, "unit_cost": 0.1}));
    let mut w = p.in_the_view();
    assert!(says(&w, "Cost (USD) per minute"));
    menu(&mut w, "settings");
    click_on(&mut w, "scenarioset.timeUnit");
    click_on(&mut w, "scenarioset.timeUnit.hour");
    click_on(&mut w, "scenarioset.ok");
    assert_eq!(clerk(&mut w, "S1", "unit_cost")["value"], 6.0);
    assert!(says(&w, "Cost (USD) per hour"));
    undo(&mut w);
    assert_eq!(clerk(&mut w, "S1", "unit_cost")["value"], 0.1);
    assert!(says(&w, "Cost (USD) per minute"));
}

/// With the costs, typed in the table.
#[test]
fn the_costs_of_a_clerk_typed_in_the_table_come_to_20_12_and_32() {
    let mut w = Process::one_clerk().in_the_view();
    type_in(&mut w, "simulation.resource.1.cost", "10");
    type_in(&mut w, "simulation.resource.1.unit_cost", "0.1");
    let run = ask(&mut w, "simulation.run", json!({}));
    let table = run["tables"].as_array().unwrap().iter().find(|table| table["name"] == "Resources").unwrap();
    let row = table["rows"].as_array().unwrap().iter().find(|row| row[0] == "Clerk").unwrap();
    assert_eq!([&row[4], &row[5], &row[6]].map(Value::as_f64), [Some(20.0), Some(12.0), Some(32.0)]);
}

#[test]
fn the_table_is_a_grid_for_the_keyboard_and_each_cell_names_its_resource_column_and_unit() {
    let mut w = Process::one_clerk().in_the_view();
    assert!(says(&w, "Clerk, Quantity: 1"));
    assert!(says(&w, "Clerk, Fixed cost (USD): 0, not set"));
    assert!(says(&w, "Clerk, Cost (USD) per minute: 0, not set"));
    let before = steps(&w);
    // A click opens the box, and Escape leaves the value and gives the keyboard back to the cell.
    click_on(&mut w, "simulation.resource.1.quantity");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(steps(&w), before);
    // The arrow moves to the next cell, Enter opens it, and Enter writes what was typed.
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "4");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!((clerk(&mut w, "S1", "cost"), steps(&w)), (json!({"value": 4.0, "from": "scenario"}), before + 1));
    assert!(says(&w, "Clerk, Fixed cost (USD): 4"));
}

#[test]
fn a_drawing_without_resources_says_so_and_offers_their_list_in_a_fold_below_level_three() {
    let mut w = Process::with_arrivals(3).in_the_view();
    assert!(element(&w, "simulation.resources.open").is_none(), "folded below level 3");
    click_on(&mut w, "simulation.resources.fold");
    assert!(says(&w, "This drawing has no resources yet."));
    click_on(&mut w, "simulation.resources.open");
    assert!(!w.state().window_state()["resources"].is_null());
}

#[test]
fn the_table_is_there_while_no_shape_is_selected() {
    let p = Process::one_clerk();
    let task = p.task;
    let mut w = p.in_the_view();
    assert!(element(&w, "simulation.resource.1.quantity").is_some());
    run_command(&mut w, "edit.select", json!({"ids": [task]}));
    assert!(element(&w, "simulation.resource.1.quantity").is_none());
}

/// In a window too low for the card, the bar beside its boxes says that more lies below, with the pointer anywhere.
#[test]
fn a_low_window_draws_the_scroll_bar_of_the_card_and_a_tall_one_draws_none() {
    for (height, drawn) in [(480.0, true), (900.0, false)] {
        let mut p = Process::with_arrivals(3);
        p.level(2);
        let mut w = edit_window_on(p.s, [760.0, height]);
        run_command(&mut w, "window.scenarioSettings", json!({}));
        w.rest();
        let at = |name: &str| element(&w, name).unwrap_or_else(|| panic!("{name} is not drawn"));
        let (name, ok) = (at("scenarioset.name"), at("scenarioset.ok"));
        let beside = Rect::from_x_y_ranges(name.max.x..=name.max.x + 34.0, name.min.y - 10.0..=ok.min.y);
        assert_eq!(!scroll_bars(&w, beside).is_empty(), drawn, "{height} points high: {:?} in {beside:?}", scroll_bars(&w, beside));
    }
}

#[test]
fn a_drawing_with_no_scenario_refuses_the_card_and_does_not_blame_the_parameters() {
    let mut w = edit_window_on(Process::drawn().s, SIZE);
    let refused = w.state_mut().execute("window.scenarioSettings", &json!({})).unwrap_err().to_string();
    assert_eq!(refused, "command `window.scenarioSettings` is not available right now: This drawing has no scenario yet.");
    assert_eq!(card(&w), Value::Null);
}

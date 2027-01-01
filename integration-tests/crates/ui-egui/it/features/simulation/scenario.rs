//! The scenarios of a drawing in the view: the choice and its menu, the card of a scenario's settings and the table of the resources.

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{RawAttrs, RawElement, RawNode};
use diacraft_engine::Session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, SavePicker};
use egui::accesskit::Role;
use egui::{Key, Modifiers, Rect, ViewportEvent, ViewportId};
use egui_kittest::kittest::{By, Queryable as _};
use serde_json::{Value, json};

use super::view::says;
use super::{Process, SIZE, TASK, element, notice, open_the_view, state};
use crate::edit::text::editing::{click_at, edit_window_on, key, type_text};
use crate::files::saving::ctrl;
use crate::panes::panes::{click_on, type_in, undo};
use crate::support::{Rest, TempDir, Window, click, fast_window, press, run_command, scroll_bars};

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
    value(w, scenario, 1, name)
}

/// What the resource `resource` has of `name` in `scenario`, with where that comes from.
fn value(w: &mut Window, scenario: &str, resource: u64, name: &str) -> Value {
    ask(w, "simulation.values", json!({"scenario": scenario, "resource": resource}))["values"][0][name].clone()
}

/// The number of the resource called `name`.
fn number(w: &mut Window, name: &str) -> u64 {
    let told = ask(w, "bpmn.resources", json!({}));
    let found = told["resources"].as_array().unwrap().iter().find(|one| one["name"] == name);
    found.unwrap_or_else(|| panic!("no resource {name}: {told}"))["resource"].as_u64().unwrap()
}

/// The clerk with a second resource, at the third level.
fn two_resources() -> Process {
    let mut p = Process::one_clerk();
    run_command_on(&mut p, "bpmn.resource_add", json!({"name": "Manager"}));
    p
}

/// Puts `text` in the box of the cell `name` and leaves the box open.
fn type_into_open_box(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// What the text box named `label` holds, if it is drawn.
fn box_value(w: &Window, label: &str) -> Option<String> {
    w.query_by_role_and_label(Role::TextInput, label).and_then(|node| node.value())
}

/// Presses the control whose accessibility node has `author` as its author id, without a pointer, and lets the window settle.
fn press_accesskit_author(w: &mut Window, author: &str) {
    let node = w.query_all(By::new().predicate(move |node| node.author_id() == Some(author))).next();
    node.unwrap_or_else(|| panic!("no control with author id {author}")).click_accesskit();
    w.step();
    w.rest();
}

/// Presses the button labelled `label` as an assistive tool does, without a pointer, and lets the window settle.
fn press_accesskit_button(w: &mut Window, label: &str) {
    w.get_by_role_and_label(Role::Button, label).click_accesskit();
    w.step();
    w.rest();
}

/// Presses the button whose label holds `part` as an assistive tool does, without a pointer, and lets the window settle.
fn press_accesskit_button_containing(w: &mut Window, part: &str) {
    let node = w.query_all(By::new().role(Role::Button).label_contains(part)).next();
    node.unwrap_or_else(|| panic!("no button with label containing {part}")).click_accesskit();
    w.step();
    w.rest();
}

/// A window on `session` with the view on and a Save dialog that answers `path`.
fn window_saving_to(session: Session, path: &Path) -> Window {
    let path = path.to_path_buf();
    let picker: SavePicker = Arc::new(move |_| Some(path.clone()));
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_save_picker(picker);
    let mut w = fast_window(app, SIZE);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    open_the_view(&mut w);
    w
}

/// What the saved drawing at `path` holds for resource 1 of scenario `S1` under `name`.
fn saved_value(path: &Path, name: &str) -> Value {
    let mut saved = Session::new();
    saved.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    saved.execute("simulation.values", &json!({"scenario": "S1", "resource": 1})).unwrap()["values"][0][name].clone()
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

/// A value typed in a cell is written when a click opens another cell, and that cell opens with its own value.
#[test]
fn a_click_on_an_earlier_cell_keeps_the_value_typed_in_a_later_one() {
    let cases = [
        ("simulation.resource.1.unit_cost", "simulation.resource.1.quantity", "Clerk, Quantity", "7", json!({"value": 7.0, "from": "scenario"})),
        (
            "simulation.resource.1.quantity",
            "simulation.resource.1.unit_cost",
            "Clerk, Cost (USD) per minute",
            "7",
            json!({"value": 7, "from": "scenario"}),
        ),
    ];
    for (typed, clicked, label, text, expected) in cases {
        let mut w = Process::one_clerk().in_the_view();
        let before = steps(&w);
        type_into_open_box(&mut w, typed, text);
        click_on(&mut w, clicked);
        let name = typed.rsplit('.').next().unwrap();
        assert_eq!(clerk(&mut w, "S1", name), expected, "typed in {name}");
        assert_eq!(steps(&w), before + 1, "typed in {name} is one step");
        let own = if clicked.ends_with(".quantity") { "1" } else { "0" };
        assert_eq!(box_value(&w, label).as_deref(), Some(own), "the clicked cell opens with its own value");
    }
}

/// A value typed in the second resource is written when a click opens a cell of the first.
#[test]
fn a_click_on_the_first_resource_keeps_the_value_typed_in_the_second() {
    let mut w = two_resources().in_the_view();
    let manager = number(&mut w, "Manager");
    let before = steps(&w);
    type_into_open_box(&mut w, &format!("simulation.resource.{manager}.cost"), "9");
    click_on(&mut w, "simulation.resource.1.quantity");
    assert_eq!(value(&mut w, "S1", manager, "cost"), json!({"value": 9.0, "from": "scenario"}));
    assert_eq!(steps(&w), before + 1, "one step");
    assert_eq!(box_value(&w, "Clerk, Quantity").as_deref(), Some("1"), "the clicked cell opens with its own value");
}

/// A refused value says why and leaves the old value, whether the next click is on an earlier or a later cell, and that cell opens.
#[test]
fn a_refused_value_says_why_and_the_clicked_cell_opens() {
    for earlier in [false, true] {
        let mut w = two_resources().in_the_view();
        let manager = number(&mut w, "Manager");
        let before = steps(&w);
        let (typed, clicked, label, own, resource) = if earlier {
            (format!("simulation.resource.{manager}.quantity"), "simulation.resource.1.quantity", "Clerk, Quantity", "1", manager)
        } else {
            ("simulation.resource.1.quantity".to_owned(), "simulation.resource.1.cost", "Clerk, Fixed cost (USD)", "0", 1)
        };
        let old = value(&mut w, "S1", resource, "quantity");
        type_into_open_box(&mut w, &typed, "abc");
        click_on(&mut w, clicked);
        assert_eq!(notice(&w), "A quantity is a whole number from 0 to 1,000,000.", "earlier={earlier}");
        assert_eq!(steps(&w), before, "a refused value writes nothing");
        assert_eq!(value(&mut w, "S1", resource, "quantity"), old, "the old value stays");
        assert_eq!(box_value(&w, label).as_deref(), Some(own), "the clicked cell opens with its own value");
    }
}

/// Escape takes back a value typed in the table and writes nothing.
#[test]
fn escape_takes_back_a_typed_value_in_the_table_and_writes_nothing() {
    let mut w = Process::one_clerk().in_the_view();
    let before = steps(&w);
    let old = clerk(&mut w, "S1", "quantity");
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "7");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(steps(&w), before, "Escape writes nothing");
    assert_eq!(clerk(&mut w, "S1", "quantity"), old, "the old value stays");
    assert_eq!(box_value(&w, "Clerk, Quantity"), None, "the box is closed");
    assert!(says(&w, "Clerk, Quantity: 1"), "the old value is shown");
}

/// A value typed in the table is counted by a run started from the pane or the ribbon.
#[test]
fn a_run_started_with_the_button_counts_with_the_value_typed_in_the_table() {
    for start in ["simulation.start", "ribbon.Process.SimulationRun"] {
        let mut w = Process::one_clerk().in_the_view();
        if start.starts_with("ribbon") {
            run_command(&mut w, "window.tab", json!({"tab": "Process"}));
        }
        type_into_open_box(&mut w, "simulation.resource.1.cost", "10");
        if start.starts_with("ribbon") {
            press(&mut w, start);
        } else {
            click_on(&mut w, start);
        }
        super::to_the_end(&mut w);
        run_command(&mut w, "window.simulationResults", json!({"table": "resources"}));
        let headings = w.state().simulation_results_headings();
        let column = headings.iter().position(|heading| heading.starts_with("Total fixed cost")).unwrap();
        let rows = w.state().simulation_results_texts();
        let clerk = rows.iter().find(|row| row[0] == "Clerk").unwrap();
        assert_eq!(clerk[column], "20.00", "started with {start}");
    }
}

/// A value typed in the table is saved by a click on Save, and the drawing is not changed after the save.
#[test]
fn a_value_typed_in_the_table_then_a_click_on_save_is_in_the_saved_file() {
    let dir = TempDir::new("table-typed-save");
    let path = dir.file("saved.diacraft");
    let mut p = Process::one_clerk();
    p.s.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = window_saving_to(p.s, &path);
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
    click_on(&mut w, "qat.Save");
    w.rest();
    assert!(path.exists(), "the drawing was saved");
    assert_eq!(saved_value(&path, "quantity"), json!({"value": 3, "from": "scenario"}), "the saved file holds the typed value");
    assert!(!w.state().is_dirty(), "the drawing is saved, not saved and then changed");
}

/// A value typed in the table is in the drawing before the window closes, and the close asks about it.
#[test]
fn a_value_typed_in_the_table_is_in_the_drawing_when_the_window_closes() {
    let mut w = Process::one_clerk().in_the_view();
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    w.step();
    assert!(w.state().prompt_open(), "the close asks about the unsaved changes");
    assert_eq!(clerk(&mut w, "S1", "quantity"), json!({"value": 3, "from": "scenario"}), "the drawing holds the typed value");
}

/// A value typed in the table is taken back alone by Undo, the step before it stands, and Redo brings it back.
#[test]
fn a_value_typed_in_the_table_then_a_click_on_undo_is_taken_back_and_one_redo_brings_it_back() {
    let mut w = Process::one_clerk().in_the_view();
    run_command(&mut w, "simulation.set", json!({"resource": 1, "cost": 5}));
    let before = steps(&w);
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
    click_on(&mut w, "qat.Undo");
    assert_eq!(clerk(&mut w, "S1", "quantity"), json!({"value": 1, "from": "scenario"}), "the typed value alone is taken back");
    assert_eq!(clerk(&mut w, "S1", "cost"), json!({"value": 5.0, "from": "scenario"}), "the step before it stands");
    assert_eq!(steps(&w), before, "one step was taken back");
    click_on(&mut w, "qat.Redo");
    assert_eq!(clerk(&mut w, "S1", "quantity"), json!({"value": 3, "from": "scenario"}), "one Redo brings the value back");
    assert_eq!(steps(&w), before + 1);
}

/// A value typed in the table is counted by a run started with Run, and the run is not old afterwards.
#[test]
fn a_click_on_run_counts_with_the_value_typed_in_the_table_and_the_run_is_not_old() {
    let mut w = Process::one_clerk().in_the_view();
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
    click_on(&mut w, "simulation.start");
    super::to_the_end(&mut w);
    run_command(&mut w, "window.simulationResults", json!({"table": "resources"}));
    let headings = w.state().simulation_results_headings();
    let column = headings.iter().position(|heading| heading.starts_with("Quantity")).unwrap();
    let rows = w.state().simulation_results_texts();
    let clerk_row = rows.iter().find(|row| row[0] == "Clerk").unwrap();
    assert_eq!(clerk_row[column], "3", "the run counts with the typed quantity");
    assert_eq!(state(&w)["old"], false, "the run is not old: the drawing did not change after it");
    assert!(!says(&w, "The drawing has changed since this run."), "the view does not say that the drawing changed since the run");
}

/// A click on a shape or on the empty page writes the value typed in the table once, as one step.
#[test]
fn a_click_on_a_shape_or_the_empty_page_writes_the_value_typed_in_the_table_once() {
    for on_shape in [true, false] {
        let p = Process::one_clerk();
        let task = p.task;
        let mut w = p.in_the_view();
        let before = steps(&w);
        type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
        if on_shape {
            click_at(&mut w, TASK.0, TASK.1);
        } else {
            click_at(&mut w, 5.0, 2.5);
        }
        assert_eq!(clerk(&mut w, "S1", "quantity"), json!({"value": 3, "from": "scenario"}), "on_shape={on_shape}");
        assert_eq!(steps(&w), before + 1, "one undo step, on_shape={on_shape}");
        let selected = w.state().selection().to_vec();
        if on_shape {
            assert_eq!(selected, [task], "the shape was selected");
        } else {
            assert!(selected.is_empty(), "the empty page cleared the selection: {selected:?}");
        }
    }
}

/// The close button of the pane writes the value typed in the table before it closes the pane.
#[test]
fn a_click_on_the_panes_close_button_writes_the_value_typed_in_the_table() {
    let mut w = Process::one_clerk().in_the_view();
    let before = steps(&w);
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
    click_on(&mut w, "pane.simulation.close");
    assert_eq!(clerk(&mut w, "S1", "quantity"), json!({"value": 3, "from": "scenario"}));
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert!(element(&w, "pane.simulation").is_none(), "the pane is closed");
}

/// A value typed in the table is written to the drawing it was typed for when another drawing comes to the front from its tab.
#[test]
fn a_drawing_brought_to_the_front_from_its_tab_keeps_the_value_typed_in_the_table() {
    let mut w = Process::one_clerk().in_the_view();
    let first_view = w.state().window_state()["views"]["active"].as_u64().unwrap();
    let other_view = w.state_mut().open_behind(Process::one_clerk().s).expect("a second drawing fits");
    w.rest();
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
    press(&mut w, &format!("view-tab.{other_view}"));
    w.rest();
    assert_eq!(clerk(&mut w, "S1", "quantity")["value"], 1, "the other drawing was not given the value");
    press(&mut w, &format!("view-tab.{first_view}"));
    w.rest();
    assert_eq!(clerk(&mut w, "S1", "quantity"), json!({"value": 3, "from": "scenario"}), "the value is in the drawing it was typed for");
}

/// A refused value typed in the table says why before Save, and the file holds the old value.
#[test]
fn a_refused_value_typed_in_the_table_says_why_and_save_writes_the_old_one() {
    let dir = TempDir::new("table-refused-save");
    let path = dir.file("saved.diacraft");
    let mut w = window_saving_to(Process::one_clerk().s, &path);
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "abc");
    let at = element(&w, "qat.Save").unwrap_or_else(|| panic!("qat.Save is not drawn")).center();
    click(&mut w, at);
    assert_eq!(notice(&w), "A quantity is a whole number from 0 to 1,000,000.", "the notice says why the value was refused");
    w.rest();
    assert!(path.exists(), "the drawing was saved");
    assert_eq!(saved_value(&path, "quantity"), json!({"value": 1, "from": "scenario"}), "the file holds the old value");
}

/// A click inside the open box keeps the edit; Escape writes nothing, and Enter and Tab write as they did.
#[test]
fn a_click_inside_the_cell_box_keeps_the_edit_and_escape_enter_and_tab_do_as_before() {
    let mut w = Process::one_clerk().in_the_view();
    let before = steps(&w);
    let cell = element(&w, "simulation.resource.1.quantity").expect("the cell is drawn");
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
    click(&mut w, cell.center());
    w.rest();
    assert_eq!(box_value(&w, "Clerk, Quantity").as_deref(), Some("3"), "a click inside the box keeps the edit");
    assert_eq!(steps(&w), before, "a click inside the box writes nothing");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(steps(&w), before, "Escape writes nothing");
    assert_eq!(clerk(&mut w, "S1", "quantity")["value"], 1, "the old value stays");
    assert_eq!(box_value(&w, "Clerk, Quantity"), None, "Escape closes the box");
    for (commit, name) in [(Key::Enter, "Enter"), (Key::Tab, "Tab")] {
        let mut w = Process::one_clerk().in_the_view();
        let before = steps(&w);
        let cell = element(&w, "simulation.resource.1.quantity").expect("the cell is drawn");
        type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
        click(&mut w, cell.center());
        w.rest();
        key(&mut w, commit, Modifiers::NONE);
        assert_eq!(clerk(&mut w, "S1", "quantity"), json!({"value": 3, "from": "scenario"}), "{name} writes the value");
        assert_eq!(steps(&w), before + 1, "{name} writes one step");
        assert_eq!(box_value(&w, "Clerk, Quantity"), None, "{name} closes the box");
    }
}

/// An assistive press on another resource's cell writes the value typed in the open box before the pressed cell opens.
#[test]
fn a_screen_reader_press_on_another_cell_keeps_the_typed_value() {
    for manager_first in [false, true] {
        let mut w = two_resources().in_the_view();
        let manager = number(&mut w, "Manager");
        let clerk_quantity = clerk(&mut w, "S1", "quantity")["value"].as_i64().unwrap();
        let manager_quantity = value(&mut w, "S1", manager, "quantity")["value"].as_i64().unwrap();
        let before = steps(&w);
        let (typed, typed_resource, clicked_label, clicked_box, own) = if manager_first {
            (
                format!("simulation.resource.{manager}.quantity"),
                manager,
                format!("Clerk, Quantity: {clerk_quantity}"),
                "Clerk, Quantity",
                clerk_quantity.to_string(),
            )
        } else {
            (
                "simulation.resource.1.quantity".to_owned(),
                1,
                format!("Manager, Quantity: {manager_quantity}"),
                "Manager, Quantity",
                manager_quantity.to_string(),
            )
        };
        type_into_open_box(&mut w, &typed, "7");
        press_accesskit_button_containing(&mut w, &clicked_label);
        assert_eq!(value(&mut w, "S1", typed_resource, "quantity"), json!({"value": 7, "from": "scenario"}), "typed in resource {typed_resource}");
        assert_eq!(steps(&w), before + 1, "one step");
        assert_eq!(box_value(&w, clicked_box).as_deref(), Some(own.as_str()), "the pressed cell opens with its own value");
    }
}

/// An assistive press on Run counts with the value typed in the open table box.
#[test]
fn a_screen_reader_press_on_run_counts_with_the_typed_value() {
    let mut w = Process::one_clerk().in_the_view();
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
    press_accesskit_button(&mut w, "Run");
    super::to_the_end(&mut w);
    run_command(&mut w, "window.simulationResults", json!({"table": "resources"}));
    let headings = w.state().simulation_results_headings();
    let column = headings.iter().position(|heading| heading.starts_with("Quantity")).unwrap();
    let rows = w.state().simulation_results_texts();
    let clerk_row = rows.iter().find(|row| row[0] == "Clerk").unwrap();
    assert_eq!(clerk_row[column], "3", "the run counts with the typed quantity");
    assert_eq!(state(&w)["old"], false, "the drawing did not change after the run");
    assert!(!says(&w, "The drawing has changed since this run."));
}

/// An assistive press on Undo writes the value typed in the open table box and takes it back alone, and Redo brings it back.
#[test]
fn a_screen_reader_press_on_undo_takes_back_the_typed_table_value() {
    let mut w = Process::one_clerk().in_the_view();
    run_command(&mut w, "simulation.set", json!({"resource": 1, "cost": 5}));
    let before = steps(&w);
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
    press_accesskit_author(&mut w, "qat.Undo");
    assert_eq!(clerk(&mut w, "S1", "quantity"), json!({"value": 1, "from": "scenario"}), "the typed value alone is taken back");
    assert_eq!(clerk(&mut w, "S1", "cost"), json!({"value": 5.0, "from": "scenario"}), "the step before it stands");
    assert_eq!(steps(&w), before, "one step was taken back");
    press_accesskit_author(&mut w, "qat.Redo");
    assert_eq!(clerk(&mut w, "S1", "quantity"), json!({"value": 3, "from": "scenario"}), "one Redo brings the value back");
    assert_eq!(steps(&w), before + 1);
}

/// An assistive press on Save writes the value typed in the open table box into the saved file.
#[test]
fn a_screen_reader_press_on_save_keeps_the_typed_table_value() {
    let dir = TempDir::new("table-accesskit-save");
    let path = dir.file("saved.diacraft");
    let mut p = Process::one_clerk();
    p.s.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = window_saving_to(p.s, &path);
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
    press_accesskit_author(&mut w, "qat.Save");
    assert!(path.exists(), "the drawing was saved");
    assert_eq!(saved_value(&path, "quantity"), json!({"value": 3, "from": "scenario"}), "the saved file holds the typed value");
    assert!(!w.state().is_dirty(), "the drawing is saved, not saved and then changed");
}

/// An assistive press on the pane's close button writes the value typed in the open table box before the pane closes.
#[test]
fn a_screen_reader_press_on_the_pane_close_keeps_the_typed_table_value() {
    let mut w = Process::one_clerk().in_the_view();
    let before = steps(&w);
    type_into_open_box(&mut w, "simulation.resource.1.quantity", "3");
    press_accesskit_button(&mut w, "Close Simulation");
    assert_eq!(clerk(&mut w, "S1", "quantity"), json!({"value": 3, "from": "scenario"}));
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert!(element(&w, "pane.simulation").is_none(), "the pane is closed");
}

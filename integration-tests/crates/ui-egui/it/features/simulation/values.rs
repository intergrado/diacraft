//! The values of the shapes selected, typed in the Simulation pane: each edit is one undo step, and what a value is and where it comes from is told in words.

use diacraft_engine::Session;
use diacraft_testkit::fixtures::landscape_session;
use egui::{Event, Key, Modifiers};
use serde_json::{Value, json};

use super::view::says;
use super::{Process, SIZE, drop_at, join, open_the_view, run};
use crate::edit::text::editing::{at, edit_window_on, key, type_text};
use crate::files::saving::ctrl;
use crate::panes::panes::{click_on, shown_in, type_in, undo};
use crate::support::{Rest, Window, input, run_command};
use crate::window::mini_toolbar::mini_toolbar::right_click;

/// Tall enough for every row of the pane.
const TALL: [f32; 2] = [1400.0, 1400.0];

const TIME: &str = "simulation.value.time";

const CASES: [Case; 13] = [
    Case { kind: "constant", numbers: &[("constant", "9")], average: "On average 9 min", refused: ("constant", "-1") },
    Case { kind: "uniform", numbers: &[("min", "5"), ("max", "15")], average: "On average 10 min", refused: ("max", "1") },
    Case { kind: "triangular", numbers: &[("min", "5"), ("mode", "10"), ("max", "18")], average: "On average 11 min", refused: ("mode", "100") },
    Case {
        kind: "normal",
        numbers: &[("mean", "20"), ("standard_deviation", "3")],
        average: "On average 20 min",
        refused: ("standard_deviation", "-1"),
    },
    Case {
        kind: "truncated_normal",
        numbers: &[("mean", "20"), ("standard_deviation", "3"), ("min", "10"), ("max", "30")],
        average: "On average 20 min",
        refused: ("standard_deviation", "-1"),
    },
    Case { kind: "log_normal", numbers: &[("mean", "8"), ("standard_deviation", "2")], average: "On average 8 min", refused: ("mean", "0") },
    Case { kind: "negative_exponential", numbers: &[("mean", "6")], average: "On average 6 min", refused: ("mean", "0") },
    Case { kind: "erlang", numbers: &[("mean", "12"), ("k", "3")], average: "On average 12 min", refused: ("k", "0") },
    Case { kind: "gamma", numbers: &[("shape", "2"), ("scale", "3")], average: "On average 6 min", refused: ("shape", "0") },
    Case { kind: "beta", numbers: &[("shape", "2"), ("scale", "2")], average: "On average 0.5 min", refused: ("scale", "0") },
    Case { kind: "weibull", numbers: &[("shape", "1"), ("scale", "4")], average: "On average 4 min", refused: ("shape", "0") },
    Case { kind: "poisson", numbers: &[("mean", "7")], average: "On average 7 min", refused: ("mean", "-1") },
    Case { kind: "binomial", numbers: &[("trials", "10"), ("probability", "0.3")], average: "On average 3 min", refused: ("probability", "2") },
];

/// A kind of time, the numbers typed for it, the average that the pane then tells, and a number of one of them that is refused.
struct Case {
    kind: &'static str,
    numbers: &'static [(&'static str, &'static str)],
    average: &'static str,
    refused: (&'static str, &'static str),
}

fn window(p: Process) -> Window {
    let mut w = edit_window_on(p.s, TALL);
    open_the_view(&mut w);
    w
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
    w.rest();
}

fn steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// The value `name` of the shape `id` as `simulation.values` answers it.
fn value_of(w: &mut Window, id: u32, name: &str) -> Value {
    let answer = w.state_mut().execute("simulation.values", &json!({"ids": [id]})).unwrap();
    answer["values"][0][name].clone()
}

fn choose(w: &mut Window, list: &str, choice: &str) {
    click_on(w, list);
    click_on(w, &format!("{list}.{choice}"));
}

fn is_drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// A sequence flow glued from `from` to `to`. → its number.
fn flow(s: &mut Session, from: u32, to: u32) -> u32 {
    let flow = drop_at(s, "bpmn.sequence-flow", (1.0, 1.0));
    for (end, id) in [("begin", from), ("end", to)] {
        run(s, "connector.reconnect", json!({"id": flow, "page": 1, "end": end, "target": {"id": id}}));
    }
    flow
}

/// The drawn process with a scenario at `level`.
fn at_level(level: u8) -> Process {
    let mut p = Process::drawn();
    run(&mut p.s, "simulation.scenario_add", json!({}));
    p.level(level);
    p
}

#[test]
fn a_time_typed_is_one_step_and_clear_gives_the_shapes_own_back() {
    let mut p = at_level(2);
    let task = p.task;
    run(&mut p.s, "simulation.rows_add", json!({"ids": [task]}));
    run(&mut p.s, "shapedata.set", json!({"id": task, "row": "BpmnProcessingTime", "value": "12 min"}));
    let mut w = window(p);
    select(&mut w, &[task]);
    assert!(says(&w, "from the shape"));
    assert_eq!(shown_in(&w, "simulation.value.time.constant"), "12");
    let before = steps(&w);
    type_in(&mut w, "simulation.value.time.constant", "10");
    assert_eq!(steps(&w), before + 1, "one value, one step");
    let typed = value_of(&mut w, task, "time");
    let held = (typed["value"]["constant"].as_f64(), &typed["value"]["unit"], &typed["from"]);
    assert_eq!(held, (Some(10.0), &json!("min"), &json!("scenario")));
    assert!(says(&w, "from this scenario"));
    click_on(&mut w, "simulation.value.time.clear");
    assert_eq!(value_of(&mut w, task, "time")["from"], json!("shape"));
    assert_eq!(shown_in(&w, "simulation.value.time.constant"), "12");
    assert!(says(&w, "from the shape"));
    assert!(!is_drawn(&w, "simulation.value.time.clear"), "there is nothing of the scenario to take back");
    undo(&mut w);
    assert_eq!(shown_in(&w, "simulation.value.time.constant"), "10");
    run_command(&mut w, "edit.redo", json!({}));
    w.rest();
    assert_eq!(shown_in(&w, "simulation.value.time.constant"), "12");
}

#[test]
fn escape_gives_the_old_text_back_and_writes_nothing() {
    let mut p = at_level(2);
    let task = p.task;
    p.set(json!({"ids": [task], "time": {"constant": 10.0, "unit": "min"}}));
    let mut w = window(p);
    select(&mut w, &[task]);
    let before = steps(&w);
    click_on(&mut w, "simulation.value.time.constant");
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "25");
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert_eq!(steps(&w), before);
    assert_eq!(shown_in(&w, "simulation.value.time.constant"), "10");
}

#[test]
fn each_kind_of_time_takes_its_numbers_tells_its_average_and_refuses_in_words() {
    let p = at_level(2);
    let task = p.task;
    let mut w = window(p);
    select(&mut w, &[task]);
    for case in CASES {
        choose(&mut w, &format!("{TIME}.kind"), case.kind);
        for (number, text) in case.numbers {
            type_in(&mut w, &format!("{TIME}.{number}"), text);
        }
        let held = value_of(&mut w, task, "time")["value"].clone();
        let kind = held["distribution"].as_str().unwrap_or("constant").to_owned();
        assert_eq!(kind, case.kind, "{held}");
        for (number, text) in case.numbers {
            assert_eq!(held[*number].as_f64(), text.parse().ok(), "{}: {held}", case.kind);
        }
        assert!(says(&w, case.average), "{}: {held}", case.kind);

        let (number, text) = case.refused;
        let name = format!("{TIME}.{number}");
        let before = steps(&w);
        type_in(&mut w, &name, text);
        assert!(w.state().pane_field_refusal(&name).is_some(), "{}: {text} is refused", case.kind);
        assert_eq!(shown_in(&w, &name), text, "{}: the text stays", case.kind);
        assert_eq!(steps(&w), before, "{}: nothing is written", case.kind);
        let (_, good) = case.numbers.iter().find(|(known, _)| *known == number).unwrap();
        type_in(&mut w, &name, good);
        assert!(w.state().pane_field_refusal(&name).is_none(), "{}: the number is taken again", case.kind);
    }
}

#[test]
fn a_change_of_kind_keeps_the_numbers_that_fit_and_writes_nothing_until_all_are_there() {
    let mut p = at_level(2);
    let task = p.task;
    p.set(json!({"ids": [task], "time": {"distribution": "normal", "mean": 20.0, "standard_deviation": 3.0, "unit": "min"}}));
    let mut w = window(p);
    select(&mut w, &[task]);
    let before = steps(&w);
    choose(&mut w, &format!("{TIME}.kind"), "truncated_normal");
    assert_eq!(shown_in(&w, "simulation.value.time.mean"), "20");
    assert_eq!(shown_in(&w, "simulation.value.time.standard_deviation"), "3");
    assert_eq!(steps(&w), before, "two numbers are missing");
    type_in(&mut w, "simulation.value.time.min", "10");
    assert_eq!(steps(&w), before, "one number is missing");
    type_in(&mut w, "simulation.value.time.max", "30");
    assert_eq!(steps(&w), before + 1);
    assert_eq!(value_of(&mut w, task, "time")["value"]["distribution"], json!("truncated_normal"));
}

#[test]
fn a_paste_of_two_columns_with_a_heading_fills_a_user_distribution() {
    let p = at_level(2);
    let task = p.task;
    let mut w = window(p);
    select(&mut w, &[task]);
    choose(&mut w, &format!("{TIME}.kind"), "user");
    input(&mut w, Event::Paste("Value\tShare\n10\t0.2\n30\t0.3\n20\t0.5".to_owned()));
    w.rest();
    assert!(says(&w, "The shares add up to 100 %. 3 points."));
    let before = steps(&w);
    click_on(&mut w, "simulation.points.ok");
    assert_eq!(steps(&w), before + 1);
    assert!(!is_drawn(&w, "simulation.points.ok"), "the card closes");
    let held = value_of(&mut w, task, "time")["value"].clone();
    let points: Vec<(f64, f64)> =
        held["points"].as_array().unwrap().iter().map(|one| (one["value"].as_f64().unwrap(), one["probability"].as_f64().unwrap())).collect();
    assert_eq!(points, [(10.0, 0.2), (30.0, 0.3), (20.0, 0.5)]);
}

#[test]
fn a_user_distribution_refuses_more_than_1000_points_and_shares_that_do_not_add_up() {
    let p = at_level(2);
    let task = p.task;
    let mut w = window(p);
    select(&mut w, &[task]);
    choose(&mut w, &format!("{TIME}.kind"), "user");
    let too_many: String = (0..1001).map(|n| format!("{n}\t1\n")).collect();
    input(&mut w, Event::Paste(too_many));
    w.rest();
    assert!(says(&w, "A user distribution has at most 1,000 points."));

    input(&mut w, Event::Paste("10\t0.5\n20\t0.4".to_owned()));
    w.rest();
    assert!(says(&w, "The shares add up to 90 %. 2 points."));
    let before = steps(&w);
    click_on(&mut w, "simulation.points.ok");
    assert!(is_drawn(&w, "simulation.points.ok"), "the card stays with the engine's words");
    assert_eq!(steps(&w), before);
    click_on(&mut w, "simulation.points.cancel");
    assert!(!is_drawn(&w, "simulation.points.ok"));
}

/// Start, an exclusive gateway and three tasks A, B and C, each to an end. → the drawing, the gateway and its three flows.
fn split() -> (Process, u32, [u32; 3]) {
    let mut s = landscape_session();
    let start = drop_at(&mut s, "bpmn.start-event", (1.0, 4.0));
    let gate = drop_at(&mut s, "bpmn.gateway", (3.0, 4.0));
    join(&mut s, start, gate);
    let flows = [("A", 6.5), ("B", 4.0), ("C", 1.5)].map(|(name, y)| {
        let task = drop_at(&mut s, "bpmn.task", (5.5, y));
        run(&mut s, "shape.set_text", json!({"id": task, "text": name}));
        let end = drop_at(&mut s, "bpmn.end-event", (8.0, y));
        join(&mut s, task, end);
        flow(&mut s, gate, task)
    });
    run(&mut s, "simulation.set", json!({"ids": [start], "arrivals": 1000}));
    run(&mut s, "simulation.scenario_set", json!({"scenario": "S1", "level": 1}));
    (Process { s, start, task: gate }, gate, flows)
}

#[test]
fn a_gateway_lists_its_ways_and_says_what_the_others_share_as_a_run_takes_them() {
    let (p, gate, [first, ..]) = split();
    let mut w = window(p);
    select(&mut w, &[gate]);
    assert!(says(&w, "The other 100 % is shared by 3 flows."));
    assert!(says(&w, "to A") && says(&w, "to B") && says(&w, "to C"), "a way with no words is named by where it leads");
    assert!(says(&w, "not set: shares what is left"));
    let before = steps(&w);
    type_in(&mut w, &format!("simulation.value.flow.{first}"), "40");
    assert_eq!(steps(&w), before + 1);
    assert!(says(&w, "The other 60 % is shared by 2 flows."));
    let held = value_of(&mut w, first, "probability");
    assert_eq!((held["value"].as_f64(), &held["from"]), (Some(0.4), &json!("scenario")));

    let light = format!("simulation.value.flow.{first}.light");
    click_on(&mut w, &light);
    assert_eq!(w.state().simulation_lit_flow(), Some(first));
    click_on(&mut w, &light);
    assert_eq!(w.state().simulation_lit_flow(), None);

    let told = w.state_mut().execute("simulation.run", &json!({})).unwrap();
    let table = told["tables"].as_array().unwrap().iter().find(|table| table["name"] == "Elements").unwrap().clone();
    let column = table["columns"].as_array().unwrap().iter().position(|words| words == "Tokens completed").unwrap();
    let completed = |name: &str| {
        let row = table["rows"].as_array().unwrap().iter().find(|cells| cells[0] == name).unwrap_or_else(|| panic!("no {name}: {told}"));
        row[column].as_f64().unwrap()
    };
    for (name, share) in [("A", 400.0), ("B", 300.0), ("C", 300.0)] {
        assert!((completed(name) - share).abs() < 60.0, "{name}: {}", completed(name));
    }
}

#[test]
fn a_share_outside_0_to_100_is_refused_under_its_box_which_keeps_the_text() {
    let (p, gate, [first, ..]) = split();
    let mut w = window(p);
    select(&mut w, &[gate]);
    let name = format!("simulation.value.flow.{first}");
    let before = steps(&w);
    type_in(&mut w, &name, "140");
    assert!(w.state().pane_field_refusal(&name).is_some());
    assert_eq!(shown_in(&w, &name), "140");
    assert_eq!(steps(&w), before);
}

#[test]
fn a_parallel_gateway_takes_no_shares() {
    let (mut p, gate, [first, ..]) = split();
    run(&mut p.s, "shapedata.set", json!({"id": gate, "row": "BpmnGatewayType", "value": "Parallel"}));
    let mut w = window(p);
    select(&mut w, &[gate]);
    assert!(says(&w, "A parallel gateway takes every way out, so it takes no shares."));
    assert!(!is_drawn(&w, &format!("simulation.value.flow.{first}")));
}

#[test]
fn shapes_with_different_times_say_so_and_a_number_typed_goes_to_both_in_one_step() {
    let mut p = at_level(2);
    let task = p.task;
    let other = drop_at(&mut p.s, "bpmn.task", (4.5, 3.0));
    p.set(json!({"ids": [task], "time": {"constant": 5.0, "unit": "min"}}));
    p.set(json!({"ids": [other], "time": {"constant": 7.0, "unit": "min"}}));
    let mut w = window(p);
    select(&mut w, &[task, other]);
    assert_eq!(shown_in(&w, "simulation.value.time.kind"), "Different values");
    assert_eq!(shown_in(&w, "simulation.value.time.constant"), "");
    let before = steps(&w);
    type_in(&mut w, "simulation.value.time.constant", "20");
    assert_eq!(steps(&w), before + 1);
    for id in [task, other] {
        assert_eq!(value_of(&mut w, id, "time")["value"]["constant"].as_f64(), Some(20.0));
    }
}

#[test]
fn a_value_of_a_level_above_the_chosen_one_stands_in_the_fold() {
    let p = at_level(1);
    let task = p.task;
    let mut w = window(p);
    select(&mut w, &[task]);
    assert!(!is_drawn(&w, "simulation.value.time.constant"));
    click_on(&mut w, "simulation.values.above");
    assert!(is_drawn(&w, "simulation.value.time.constant"));
}

#[test]
fn a_sub_process_with_content_takes_no_processing_time_and_says_why() {
    let mut p = at_level(2);
    let sub = drop_at(&mut p.s, "bpmn.expanded-sub-process", (4.5, 3.0));
    let inside = drop_at(&mut p.s, "bpmn.task", (4.5, 3.0));
    run(&mut p.s, "container.add_member", json!({"ids": [inside], "container": sub}));
    let mut w = window(p);
    select(&mut w, &[sub]);
    assert!(says(&w, "It holds activities of its own, so their times count, not one of its own."));
    assert!(!is_drawn(&w, "simulation.value.time.constant"));
}

#[test]
fn a_number_is_read_with_the_persons_decimal_sign() {
    let p = at_level(2);
    let task = p.task;
    let mut w = window(p);
    w.state_mut().set_simulation_number_region("de-DE");
    select(&mut w, &[task]);
    type_in(&mut w, "simulation.value.time.constant", "12,5");
    assert_eq!(value_of(&mut w, task, "time")["value"]["constant"].as_f64(), Some(12.5));
    assert_eq!(shown_in(&w, "simulation.value.time.constant"), "12,5");
}

#[test]
fn needs_are_listed_from_the_drawing_and_their_quantity_typed() {
    let mut p = at_level(3);
    let task = p.task;
    let clerk = run(&mut p.s, "bpmn.resource_add", json!({"name": "Clerk"}))["resource"].as_u64().unwrap();
    let van = run(&mut p.s, "bpmn.resource_add", json!({"name": "Van"}))["resource"].as_u64().unwrap();
    let mut w = window(p);
    select(&mut w, &[task]);
    assert!(says(&w, "not set: nobody"));
    let add = "simulation.value.needs.add";
    choose(&mut w, add, &clerk.to_string());
    choose(&mut w, add, &van.to_string());
    choose(&mut w, "simulation.value.needs.how", "any");
    type_in(&mut w, "simulation.value.needs.1", "2");
    let held = value_of(&mut w, task, "needs")["value"].clone();
    assert_eq!(held, json!({"any": [{"resource": clerk, "quantity": 1}, {"resource": van, "quantity": 2}]}));
    click_on(&mut w, "simulation.value.needs.0.remove");
    assert_eq!(value_of(&mut w, task, "needs")["value"], json!({"all": [{"resource": van, "quantity": 2}]}));
}

/// Opens the right-click menu of the shape at `(x, y)` and its Data submenu.
fn data_menu(w: &mut Window, (x, y): (f64, f64)) {
    let on_shape = at(w, x, y);
    right_click(w, on_shape);
    click_on(w, "menu.CanvasData");
}

#[test]
fn the_shape_menu_adds_the_rows_of_the_activities_selected_and_says_what_it_passed_over() {
    let p = Process::drawn();
    let (task, start) = (p.task, p.start);
    let mut w = edit_window_on(p.s, SIZE);
    // A start event takes no rows.
    select(&mut w, &[task, start]);
    data_menu(&mut w, super::TASK);
    click_on(&mut w, "menu.CanvasSimulationRows");
    assert_eq!(super::notice(&w), "1 shape was passed over.");
    let fields = w.state_mut().execute("shapedata.list", &json!({"id": task})).unwrap().to_string();
    assert!(fields.contains("BpmnProcessingTime") && fields.contains("BpmnFixedCost"), "{fields}");
}

#[test]
fn the_menu_of_a_plain_shape_has_no_simulation_rows() {
    let mut s = landscape_session();
    let plain = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0}))["id"].as_u64().unwrap();
    let mut w = edit_window_on(s, SIZE);
    select(&mut w, &[u32::try_from(plain).unwrap()]);
    data_menu(&mut w, (4.0, 4.0));
    assert!(is_drawn(&w, "menu.CanvasShapeData"), "the submenu is open");
    assert!(!is_drawn(&w, "menu.CanvasSimulationRows"));
}

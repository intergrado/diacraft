//! A page of BPMN shapes drawn, checked and run by commands: the numbers of the vectors, the same in each format that keeps a
//! drawing, and a drawing that a run leaves as it was.

mod findings;
mod help_topic;
mod pages;
mod simulation_export;

use diacraft_engine::Session;
use diacraft_engine::simulation::{Level, NodeId, Run, prepare, shares};
use serde_json::{Value as Json, json};

use super::simulation_values::second_vector;
use crate::draw::shapes::edit::doc;
use crate::support::glue_target::on_shape;
use crate::support::native_common::{Dir, opened};
use crate::support::simulation_drawing::Process;
use crate::{blank_session, run, snapshot};

/// A page of a drawing on which a test puts BPMN shapes.
pub(super) struct Drawn {
    pub(super) s: Session,
    /// The `ID` of the page that the next shape goes to.
    pub(super) page: u32,
}

impl Drawn {
    pub(super) fn new() -> Drawn {
        Drawn { s: blank_session(), page: 1 }
    }

    /// Drops the master `bpmn.<master>` at (`x`, `y`) in inches and writes `name` on it, if it is not empty.
    pub(super) fn step(&mut self, master: &str, name: &str, x: f64, y: f64) -> u32 {
        let told = run(&mut self.s, "shape.drop", json!({"master": format!("bpmn.{master}"), "stencil": "bpmn", "page": self.page, "x": x, "y": y}));
        let id = number(&told["id"]);
        if !name.is_empty() {
            run(&mut self.s, "shape.set_text", json!({"id": id, "page": self.page, "text": name}));
        }
        id
    }

    /// Joins `from` to `to` by a flow of the master `bpmn.<master>`.
    pub(super) fn join_by(&mut self, master: &str, from: u32, to: u32) -> u32 {
        let flow = self.step(master, "", 1.0, 1.0);
        for (end, id) in [("begin", from), ("end", to)] {
            let target = on_shape(&self.s, self.page, id);
            run(&mut self.s, "connector.reconnect", json!({"id": flow, "page": self.page, "end": end, "target": target}));
        }
        flow
    }

    pub(super) fn join(&mut self, from: u32, to: u32) -> u32 {
        self.join_by("sequence-flow", from, to)
    }

    /// Joins each of `steps` to the next.
    pub(super) fn row(&mut self, steps: &[u32]) {
        for pair in steps.windows(2) {
            self.join(pair[0], pair[1]);
        }
    }

    /// Gives the shape `id` the value `value` in its Shape Data row `row`.
    pub(super) fn say(&mut self, id: u32, row: &str, value: impl Into<Json>) {
        let value: Json = value.into();
        run(&mut self.s, "shapedata.set", json!({"id": id, "page": self.page, "row": row, "value": value}));
    }

    /// Gives `ids` of the page the values `values` of the simulation.
    pub(super) fn set(&mut self, ids: &[u32], values: Json) {
        let mut params = values;
        params["ids"] = json!(ids);
        params["page"] = json!(self.page);
        run(&mut self.s, "simulation.set", params);
    }
}

pub(super) fn number(value: &Json) -> u32 {
    u32::try_from(value.as_u64().unwrap_or_else(|| panic!("not a number: {value}"))).unwrap()
}

/// A time that is always `minutes`.
pub(super) fn minutes(minutes: f64) -> Json {
    json!({"constant": minutes, "unit": "min"})
}

/// The rows of the table `table` of a run's answer.
pub(super) fn rows<'a>(answer: &'a Json, table: &str) -> &'a [Json] {
    let table = answer["tables"].as_array().unwrap().iter().find(|told| told["name"] == table);
    table.and_then(|table| table["rows"].as_array()).unwrap_or_else(|| panic!("no such table in {answer}"))
}

/// The cell in `column` of the first row whose name is `row`.
pub(super) fn cell<'a>(answer: &'a Json, table: &str, row: &str, column: &str) -> &'a Json {
    let columns = answer["tables"].as_array().unwrap().iter().find(|told| told["name"] == table).unwrap()["columns"].as_array().unwrap();
    let at = columns.iter().position(|words| words == column).unwrap_or_else(|| panic!("no {column} in {columns:?}"));
    &rows(answer, table).iter().find(|cells| cells[0] == row).unwrap_or_else(|| panic!("no row {row} in {answer}"))[at]
}

/// Checks each (table, row, column) against its number, to the ninth decimal.
pub(super) fn assert_cells(answer: &Json, table: &str, wanted: &[(&str, &str, f64)]) {
    for (row, column, number) in wanted {
        let told = cell(answer, table, row, column).as_f64().unwrap_or_else(|| panic!("no number for {row}, {column} in {answer}"));
        assert!((told - number).abs() < 1e-9, "{table}, {row}, {column}: {told} and not {number}");
    }
}

/// The words of the findings or the notes of an answer.
pub(super) fn words(told: &Json) -> Vec<&str> {
    told.as_array().unwrap().iter().map(|one| one["words"].as_str().unwrap()).collect()
}

fn answer(s: &mut Session, params: Json) -> Json {
    run(s, "simulation.run", params)
}

/// The scenario on its drawing, whose shapes are called Start, A and End: two tokens a minute apart, an hour of work, one clerk.
fn one_clerk() -> Process {
    let mut p = second_vector();
    for (id, name) in [(p.start, "Start"), (p.task, "A"), (p.end, "End")] {
        run(&mut p.s, "shape.set_text", json!({"id": id, "text": name}));
    }
    p
}

/// V1.
#[test]
fn flows_without_a_probability_share_what_the_others_leave() {
    let mut d = Drawn::new();
    let (start, choice) = (d.step("start-event", "Start", 1.0, 5.0), d.step("gateway", "Which?", 3.0, 5.0));
    d.join(start, choice);
    let mut flows = Vec::new();
    for (name, y) in [("A", 2.0), ("B", 4.0), ("C", 6.0)] {
        let task = d.step("task", name, 6.0, y);
        flows.push(d.join(choice, task));
    }
    d.set(&[flows[0]], json!({"probability": 0.4}));
    let of_choice = |s: &Session| {
        let ready = prepare(doc(s), 1, Some("S1"), Level::Validation).unwrap();
        let at = ready.model.nodes.iter().position(|node| node.name == "Which?").unwrap();
        shares(&ready.model, &ready.scenario, NodeId(u32::try_from(at).unwrap()))
    };
    let near = |told: &[f64], wanted: &[f64]| told.len() == wanted.len() && told.iter().zip(wanted).all(|(one, other)| (one - other).abs() < 1e-9);
    let told = of_choice(&d.s);
    assert!(near(&told, &[0.4, 0.3, 0.3]), "{told:?}");
    d.set(&[flows[0]], json!({"probability": null}));
    let task = d.step("task", "D", 6.0, 8.0);
    d.join(choice, task);
    let told = of_choice(&d.s);
    assert!(near(&told, &[0.25; 4]), "{told:?}");
}

/// V2, with the first seed that sends two tokens each way.
#[test]
fn the_time_of_a_process_is_that_of_each_way_through_it() {
    let mut d = Drawn::new();
    let (start, first) = (d.step("start-event", "Start", 1.0, 5.0), d.step("task", "T1", 3.0, 5.0));
    let choice = d.step("gateway", "Which?", 5.0, 5.0);
    let (second, third) = (d.step("task", "T2", 7.0, 3.0), d.step("task", "T3", 7.0, 7.0));
    let end = d.step("end-event", "End", 9.0, 5.0);
    d.row(&[start, first, choice, second, end]);
    d.row(&[choice, third, end]);
    d.set(&[start], json!({"arrivals": 4}));
    for (task, time) in [(first, 60.0), (second, 120.0), (third, 180.0)] {
        d.set(&[task], json!({"time": minutes(time)}));
    }
    let two_each_way = (1..=200).find_map(|seed| {
        run(&mut d.s, "simulation.scenario_set", json!({"scenario": "S1", "seed": seed}));
        let told = answer(&mut d.s, json!({"level": 2}));
        (cell(&told, "Elements", "T2", "Tokens completed") == 2).then_some(told)
    });
    let told = two_each_way.expect("a seed that sends two tokens each way");
    assert_cells(&told, "Elements", &[("T1", "Total time", 240.0), ("T2", "Total time", 240.0), ("T3", "Total time", 360.0)]);
    let process = &rows(&told, "Processes")[0];
    let name = process[0].as_str().unwrap();
    let times = [("Total time", 840.0), ("Shortest time", 180.0), ("Longest time", 240.0), ("Average time", 210.0)];
    assert_cells(&told, "Processes", &times.map(|(column, time)| (name, column, time)));
}

/// What say of [`one_clerk`].
fn assert_one_clerk(told: &Json) {
    assert_cells(
        told,
        "Elements",
        &[
            ("A", "Tokens completed", 2.0),
            ("A", "Waiting, shortest", 0.0),
            ("A", "Waiting, longest", 59.0),
            ("A", "Waiting, average", 29.5),
            ("A", "Waiting, deviation", 29.5),
            ("A", "Waiting, total", 59.0),
            ("A", "Total fixed cost", 6.0),
        ],
    );
    assert_cells(
        told,
        "Resources",
        &[("Clerk", "Total fixed cost", 20.0), ("Clerk", "Total cost by time", 12.0), ("Clerk", "Total cost", 32.0), ("Total", "Total cost", 32.0)],
    );
    let process = &rows(told, "Processes")[0];
    let name = process[0].as_str().unwrap();
    assert_cells(told, "Processes", &[(name, "Shortest time", 60.0), (name, "Longest time", 119.0)]);
}

#[test]
fn a_token_waits_for_the_one_clerk_and_both_are_paid_for() {
    let mut p = one_clerk();
    let told = answer(&mut p.s, json!({}));
    assert_one_clerk(&told);
    let length = json!({"value": 120.0, "unit": "min"});
    let of_run = json!({"scenario": "S1", "page": 1, "level": 3, "ended": "done", "length": length, "created": 2, "completed": 2});
    for (key, value) in of_run.as_object().unwrap() {
        assert_eq!(&told[key], value, "{key}");
    }
    assert_eq!(told["notes"], json!([]));
    assert_eq!((cell(&told, "Elements", "A", "page"), cell(&told, "Elements", "A", "id")), (&json!(1), &json!(p.task)));
}

#[test]
fn a_drawing_opened_from_each_format_runs_to_the_same_last_digit() {
    let dir = Dir::new();
    let mut p = one_clerk();
    // Times that are drawn show a difference that constants would hide.
    let time = json!({"distribution": "truncated_normal", "mean": 12.5, "standard_deviation": 3.0, "min": 5.0, "max": 30.0, "unit": "min"});
    run(&mut p.s, "simulation.set", json!({"ids": [p.task], "time": time}));
    run(&mut p.s, "simulation.set", json!({"ids": [p.start], "arrivals": 200}));
    let (checked, told) = (run(&mut p.s, "simulation.check", json!({})), answer(&mut p.s, json!({})));
    for extension in ["vsdx", "odg", "diacraft"] {
        let path = dir.path(&format!("process.{extension}"));
        run(&mut p.s, "file.save_as", json!({"path": path}));
        let mut again = opened(&path);
        assert_eq!(run(&mut again, "simulation.check", json!({})), checked, "{extension}");
        assert_eq!(answer(&mut again, json!({})), told, "{extension}");
    }
}

#[test]
fn a_check_and_a_run_leave_the_drawing_its_steps_and_its_revision_as_they_were() {
    let mut p = one_clerk();
    let before = snapshot(&p.s);
    run(&mut p.s, "simulation.check", json!({}));
    answer(&mut p.s, json!({}));
    p.s.execute("simulation.run", &json!({"scenario": "S9"})).unwrap_err();
    assert!(snapshot(&p.s) == before);
}

/// V5.
#[test]
fn a_split_without_a_join_brings_more_tokens_to_the_end_than_came_in_and_a_note_says_so() {
    let mut d = Drawn::new();
    let (start, split) = (d.step("start-event", "Start", 1.0, 5.0), d.step("gateway", "Both", 3.0, 5.0));
    let end = d.step("end-event", "E", 6.0, 5.0);
    d.say(split, "BpmnGatewayType", "Parallel");
    d.row(&[start, split, end]);
    d.join(split, end);
    d.set(&[start], json!({"arrivals": 10}));
    let told = answer(&mut d.s, json!({}));
    assert_eq!((&told["level"], cell(&told, "Elements", "E", "Tokens completed")), (&json!(1), &json!(20)));
    let name = doc(&d.s).page(1).unwrap().name.to_string();
    assert_eq!(words(&told["notes"]), [format!("10 tokens started in {name} and 20 reached an end event. A split may lack its join.")]);
    assert_eq!(told["notes"][0]["kind"], "more_ends");
}

/// V7.
#[test]
fn a_seed_gives_one_run_and_another_seed_another() {
    let mut p = one_clerk();
    let time = json!({"distribution": "negative_exponential", "mean": 4, "unit": "min"});
    run(&mut p.s, "simulation.set", json!({"ids": [p.task], "time": time}));
    run(&mut p.s, "simulation.set", json!({"ids": [p.start], "arrivals": 50}));
    let first = answer(&mut p.s, json!({}));
    assert_eq!(answer(&mut p.s, json!({})), first);
    run(&mut p.s, "simulation.scenario_set", json!({"scenario": "S1", "seed": 2}));
    assert_ne!(answer(&mut p.s, json!({}))["length"], first["length"]);
}

/// V8.
#[test]
fn a_duration_cuts_the_run_and_what_ends_at_that_moment_counts() {
    let mut p = one_clerk();
    for (duration, length, completed, share) in
        [(Json::Null, 120.0, 2, 1.0), (json!(240), 240.0, 2, 0.5), (json!(120), 120.0, 2, 1.0), (json!(90), 90.0, 1, 1.0), (json!(60), 60.0, 1, 1.0)]
    {
        run(&mut p.s, "simulation.scenario_set", json!({"scenario": "S1", "duration": duration}));
        let told = answer(&mut p.s, json!({}));
        assert_eq!(told["length"], json!({"value": length, "unit": "min"}), "{duration}");
        for step in ["A", "End"] {
            assert_eq!(cell(&told, "Elements", step, "Tokens completed"), &json!(completed), "{duration}: {step}");
        }
        assert_cells(&told, "Resources", &[("Clerk", "Utilization", share)]);
    }
    run(&mut p.s, "simulation.scenario_set", json!({"scenario": "S1", "duration": null}));
    run(&mut p.s, "simulation.set", json!({"resource": 1, "quantity": 2}));
    let told = answer(&mut p.s, json!({}));
    assert_eq!(told["length"]["value"], json!(61.0));
    assert_cells(&told, "Resources", &[("Clerk", "Utilization", 120.0 / 122.0)]);
}

/// V9.
#[test]
fn tokens_that_come_for_ever_need_a_duration_and_none_comes_at_its_end() {
    let mut p = one_clerk();
    run(&mut p.s, "simulation.set", json!({"ids": [p.start], "arrivals": null, "interval": minutes(5.0)}));
    for (duration, created) in [(12, 3), (10, 2)] {
        run(&mut p.s, "simulation.scenario_set", json!({"scenario": "S1", "duration": duration}));
        let told = answer(&mut p.s, json!({}));
        assert_eq!((&told["created"], &told["ended"]), (&json!(created), &json!("duration")), "{duration}");
    }
    run(&mut p.s, "simulation.scenario_set", json!({"scenario": "S1", "duration": null}));
    let refused = p.s.execute("simulation.run", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("Start never stops. Give it a number of arrivals, or give the scenario a duration."), "{refused}");
    let checked = run(&mut p.s, "simulation.check", json!({}));
    assert_eq!((&checked["can_run"], &checked["findings"][0]["id"]), (&json!(false), &json!(p.start)));
}

/// V10.
#[test]
fn a_token_waits_for_ever_for_what_there_is_none_of() {
    let mut p = one_clerk();
    run(&mut p.s, "simulation.set", json!({"resource": 1, "quantity": 0}));
    run(&mut p.s, "simulation.set", json!({"ids": [p.start], "arrivals": 1}));
    let told = answer(&mut p.s, json!({}));
    assert_eq!((&told["length"]["value"], cell(&told, "Resources", "Clerk", "Utilization")), (&json!(0.0), &Json::Null));
    assert_eq!(words(&told["notes"]), ["1 token waits at A for resources that never come free."]);
    assert_eq!((&told["notes"][0]["kind"], &told["notes"][0]["id"]), (&json!("wait_for_resources"), &json!(p.task)));
}

#[test]
fn a_run_stopped_after_a_thousand_events_is_where_the_same_steps_taken_by_hand_are() {
    let mut p = one_clerk();
    run(&mut p.s, "simulation.set", json!({"ids": [p.start], "arrivals": 5_000}));
    let told = answer(&mut p.s, json!({"events": 1_000}));
    let ready = prepare(doc(&p.s), 1, Some("S1"), Level::Resources).unwrap();
    let mut by_hand = Run::new(ready.model, ready.scenario, Level::Resources).unwrap();
    by_hand.step(1_000);
    by_hand.stop();
    let (progress, results) = (by_hand.progress(), by_hand.results());
    assert_eq!((&told["ended"], &told["events"]), (&json!("stopped"), &json!(progress.events)));
    assert!(progress.events >= 1_000, "{}", progress.events);
    assert_eq!((&told["created"], &told["completed"]), (&json!(progress.created), &json!(progress.completed)));
    let completed: Vec<Json> = results.nodes.iter().map(|node| json!(node.completed)).collect();
    let in_table: Vec<Json> = ["Start", "A", "End"].iter().map(|name| cell(&told, "Elements", name, "Tokens completed").clone()).collect();
    assert_eq!(in_table, completed);
    let to_the_end = answer(&mut p.s, json!({"events": 20_000_000}));
    assert_eq!((&to_the_end["ended"], &to_the_end["completed"]), (&json!("done"), &json!(5_000)));
}

#[test]
fn a_run_without_tables_answers_the_rest() {
    let mut p = one_clerk();
    let mut all = answer(&mut p.s, json!({}));
    assert!(all.as_object_mut().unwrap().remove("tables").is_some());
    assert_eq!(answer(&mut p.s, json!({"tables": false})), all);
}

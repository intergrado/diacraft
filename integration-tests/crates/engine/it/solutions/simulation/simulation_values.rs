//! The vectors of the values of a simulation as the commands set and answer them.

use diacraft_doc::{Cell, CellAddr, RowKey, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::connect::conn_points::conn_points::put_cell;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::run;
use crate::support::simulation::{element, simulate, text};
use crate::support::simulation_drawing::{Process, process, refused, values_of};

/// The `simulation` element of the drawing with one scenario, `seed` 1, minutes and dollars, that holds `entries`, at the level `level`.
fn one_scenario(name: &str, entries: &str, level: u32) -> String {
    format!(
        r#"<dc:simulation><bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpsim:Scenario id="S1" name="{name}" vendor="DiaCraft"><bpsim:ScenarioParameters seed="1" baseTimeUnit="min" baseCurrencyUnit="USD"/>{entries}<bpsim:VendorExtension name="app.diacraft"><dc:scenario level="{level}"/></bpsim:VendorExtension></bpsim:Scenario></bpsim:BPSimData></dc:simulation>"#
    )
}

fn entry(element: &str, inside: &str) -> String {
    format!(r#"<bpsim:ElementParameters elementRef="{element}">{inside}</bpsim:ElementParameters>"#)
}

fn selection(element: &str, expression: &str) -> String {
    entry(
        element,
        &format!(
            r#"<bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{expression}"/></bpsim:Selection></bpsim:ResourceParameters>"#
        ),
    )
}

fn set(s: &mut Session, params: Json) -> Json {
    run(s, "simulation.set", params)
}

/// The scenario on the drawing, set in the order of the vector.
pub(super) fn second_vector() -> Process {
    let mut p = process();
    run(&mut p.s, "simulation.scenario_add", json!({"name": "Today"}));
    run(&mut p.s, "simulation.scenario_set", json!({"scenario": "S1", "level": 3}));
    set(&mut p.s, json!({"ids": [p.start], "arrivals": 2, "interval": {"constant": 1, "unit": "min"}}));
    let needs = json!({"all": [{"resource": 1, "quantity": 1}]});
    set(&mut p.s, json!({"ids": [p.task], "time": {"constant": 60, "unit": "min"}, "cost": 3, "needs": needs}));
    set(&mut p.s, json!({"resource": 1, "quantity": 1, "cost": 10, "unit_cost": 0.1}));
    p
}

/// The entries of the scenario.
fn second_entries(p: &Process) -> String {
    let start = entry(
        &format!("p1.s{}", p.start),
        r#"<bpsim:ControlParameters><bpsim:InterTriggerTimer><bpsim:NumericParameter value="1" timeUnit="min"/></bpsim:InterTriggerTimer><bpsim:TriggerCount><bpsim:NumericParameter value="2"/></bpsim:TriggerCount></bpsim:ControlParameters>"#,
    );
    let task = entry(
        &format!("p1.s{}", p.task),
        r#"<bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="60" timeUnit="min"/></bpsim:ProcessingTime></bpsim:TimeParameters><bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="3"/></bpsim:FixedCost></bpsim:CostParameters>"#,
    );
    let resource = entry(
        "r1",
        r#"<bpsim:ResourceParameters><bpsim:Quantity><bpsim:NumericParameter value="1"/></bpsim:Quantity></bpsim:ResourceParameters><bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="10"/></bpsim:FixedCost><bpsim:UnitCost><bpsim:FloatingParameter value="0.1"/></bpsim:UnitCost></bpsim:CostParameters>"#,
    );
    start + &task + &resource
}

#[test]
fn bpsim_v1_the_first_value_makes_the_scenario_in_one_step_and_undo_takes_it() {
    let mut p = process();
    let steps = p.s.history().unwrap().undo_len();
    let answer = set(&mut p.s, json!({"page": 1, "ids": [p.start], "arrivals": 1000}));
    assert_eq!((answer["scenario"].as_str(), answer["changed"].as_bool()), (Some("S1"), Some(true)), "{answer}");
    assert_eq!(p.s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(run(&mut p.s, "edit.undo", json!({}))["label"], json!("Simulation Values"));
    assert!(element(doc(&p.s)).is_none());
    run(&mut p.s, "edit.redo", json!({}));
    let arrivals = entry(
        &format!("p1.s{}", p.start),
        r#"<bpsim:ControlParameters><bpsim:TriggerCount><bpsim:NumericParameter value="1000"/></bpsim:TriggerCount></bpsim:ControlParameters>"#,
    );
    assert_eq!(text(doc(&p.s)), one_scenario("Scenario 1", &arrivals, 1));
}

#[test]
fn bpsim_v2_the_values_are_written_in_the_form_of_bpsim_and_a_need_that_responsible_says_has_no_entry() {
    let p = second_vector();
    assert_eq!(text(doc(&p.s)), one_scenario("Today", &second_entries(&p), 3));
}

#[test]
fn bpsim_v3_needs_replace_every_entry_of_a_role_and_write_only_what_differs_from_responsible() {
    let mut p = second_vector();
    let clerk = |quantity: u32| format!("bpsim:getResource('r1',{quantity})");
    let finance = |quantity: u32| format!("bpsim:getResource('r2',{quantity})");
    let either = "bpsim:orResource([bpsim:getResource('r1',1),bpsim:getResource('r2',1)])".to_owned();
    let need = |resource: u32, quantity: u32| json!({"resource": resource, "quantity": quantity});
    let cases: [(Json, Vec<(u32, String)>); 6] = [
        (json!({"all": [need(1, 2)]}), vec![(1, clerk(2))]),
        (json!({"all": [need(1, 1), need(2, 3)]}), vec![(2, finance(3))]),
        (json!({"all": [need(2, 1)]}), vec![(2, finance(1)), (1, clerk(0))]),
        (json!({"any": [need(1, 1), need(2, 1)]}), vec![(1, either)]),
        (json!({"all": []}), vec![(1, clerk(0))]),
        (Json::Null, Vec::new()),
    ];
    for (needs, entries) in cases {
        set(&mut p.s, json!({"ids": [p.task], "needs": needs}));
        let held = text(doc(&p.s));
        assert_eq!(held.matches("<bpsim:Selection>").count(), entries.len(), "{needs}: {held}");
        for (role, expression) in entries {
            let one = selection(&format!("p1.s{}.r{role}", p.task), &expression);
            assert!(held.contains(&one), "{needs}: {one} in {held}");
        }
    }
}

#[test]
fn bpsim_v5_a_distribution_is_answered_as_it_was_given_and_a_broken_one_is_refused() {
    let mut p = second_vector();
    let given = json!({"distribution": "truncated_normal", "mean": 12.5, "standard_deviation": 3.0, "min": 5.0, "max": 30.0, "unit": "min"});
    set(&mut p.s, json!({"ids": [p.task], "time": given}));
    let written = r#"<bpsim:TruncatedNormalDistribution timeUnit="min" mean="12.5" standardDeviation="3" min="5" max="30"/>"#;
    assert!(text(doc(&p.s)).contains(written), "{}", text(doc(&p.s)));
    assert_eq!(values_of(&mut p.s, "S1", p.task)["time"], json!({"value": given, "from": "scenario"}));
    let with = |key: &str, value: Json| {
        let mut broken = given.clone();
        broken[key] = value;
        broken
    };
    let mut without_mean = given.clone();
    without_mean.as_object_mut().unwrap().remove("mean");
    for (time, words) in [
        (with("min", json!(31.0)), "The lowest value is above the highest."),
        (with("standard_deviation", json!(-1.0)), "The standard deviation is below zero."),
        (without_mean, "missing `mean`"),
        (with("mean", json!("NaN")), "`mean` must be a number"),
    ] {
        let error = refused(&mut p.s, "simulation.set", json!({"ids": [p.task], "time": time}));
        assert!(error.contains(words), "{error}");
    }
}

/// An entry that gives the task a processing time of `value` in `unit`.
fn time_entry(task: u32, value: u32, unit: &str) -> String {
    entry(
        &format!("p1.s{task}"),
        &format!(
            r#"<bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="{value}" timeUnit="{unit}"/></bpsim:ProcessingTime></bpsim:TimeParameters>"#
        ),
    )
}

#[test]
fn bpsim_v8_a_value_comes_from_the_scenario_from_one_it_inherits_from_the_row_or_from_the_default() {
    let mut p = process();
    run(&mut p.s, "simulation.rows_add", json!({"ids": [p.task, p.out]}));
    for (id, row, value) in [(p.task, "BpmnProcessingTime", "10 min"), (p.task, "BpmnFixedCost", "4"), (p.out, "BpmnProbability", "40")] {
        run(&mut p.s, "shapedata.set", json!({"id": id, "row": row, "value": value}));
    }
    let scenarios = format!(
        r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpsim:Scenario id="S1" name="One"><bpsim:ScenarioParameters baseTimeUnit="s"/></bpsim:Scenario><bpsim:Scenario id="S2" name="Two" inherits="S1">{}</bpsim:Scenario></bpsim:BPSimData>"#,
        time_entry(p.task, 20, "min")
    );
    simulate(&mut p.s, &scenarios);
    let of = |value: Json, from: &str| json!({"value": value, "from": from});
    let time = |value: f64, unit: &str| json!({"constant": value, "unit": unit});

    let first = values_of(&mut p.s, "S1", p.task);
    assert_eq!(first["time"], of(time(10.0, "min"), "shape"), "{first}");
    assert_eq!(first["cost"], of(json!(4.0), "shape"));
    assert_eq!(values_of(&mut p.s, "S1", p.out)["probability"], of(json!(0.4), "shape"));
    let second = values_of(&mut p.s, "S2", p.task);
    assert_eq!((&second["time"], &second["cost"]), (&of(time(20.0, "min"), "scenario"), &of(json!(4.0), "shape")));

    // A number typed into the cell takes the unit the cell shows, so the row still holds minutes.
    run(&mut p.s, "sheet.set_cell", json!({"id": p.task, "cell": "Prop.BpmnProcessingTime.Value", "formula": "12"}));
    assert_eq!(values_of(&mut p.s, "S1", p.task)["time"], of(time(12.0, "min"), "shape"));
    // A plain number, as a file may hold it, has no unit and is in the scenario's own.
    let cell = CellAddr::in_row("Property", None, RowKey::name("BpmnProcessingTime"), "Value");
    put_cell(&mut p.s, p.task, &cell, Cell::constant(Value::from_text("10")));
    assert_eq!(values_of(&mut p.s, "S1", p.task)["time"], of(time(10.0, "s"), "shape"));

    set(&mut p.s, json!({"scenario": "S1", "ids": [p.task], "time": 30}));
    assert_eq!(values_of(&mut p.s, "S1", p.task)["time"], of(time(30.0, "s"), "scenario"));
    assert_eq!(values_of(&mut p.s, "S2", p.task)["time"], of(time(20.0, "min"), "scenario"));
    set(&mut p.s, json!({"scenario": "S2", "ids": [p.task], "time": null}));
    assert_eq!(values_of(&mut p.s, "S2", p.task)["time"], of(time(30.0, "s"), "inherited"));

    run(&mut p.s, "sheet.set_cell", json!({"id": p.task, "cell": "Prop.BpmnProcessingTime.Value", "formula": "\"about ten\""}));
    assert_eq!(values_of(&mut p.s, "S1", p.task)["time"], of(time(30.0, "s"), "scenario"));
    set(&mut p.s, json!({"scenario": "S1", "ids": [p.task], "time": null}));
    let answer = run(&mut p.s, "simulation.values", json!({"scenario": "S1", "ids": [p.task]}));
    assert_eq!(answer["values"][0]["time"], of(time(0.0, "s"), "default"), "{answer}");
    assert_eq!(answer["unread"][0]["id"], json!(p.task), "{answer}");
}

#[test]
fn bpsim_v9_another_time_unit_changes_no_meaning_and_back_again_changes_no_byte() {
    let mut p = second_vector();
    let before = text(doc(&p.s));
    run(&mut p.s, "simulation.scenario_set", json!({"scenario": "S1", "time_unit": "hour"}));
    let held = text(doc(&p.s));
    for part in [
        r#"baseTimeUnit="hour""#,
        r#"<bpsim:NumericParameter value="1" timeUnit="min"/>"#,
        r#"<bpsim:NumericParameter value="60" timeUnit="min"/>"#,
        r#"<bpsim:UnitCost><bpsim:NumericParameter value="6"/></bpsim:UnitCost>"#,
    ] {
        assert!(held.contains(part), "{part} in {held}");
    }
    run(&mut p.s, "simulation.scenario_set", json!({"scenario": "S1", "time_unit": "min"}));
    assert_eq!(text(doc(&p.s)), before);
}

/// The scenarios `S1` to `S<count>`, each inheriting from the next, the last one holding `entry`.
fn chain(count: u32, entry: &str) -> String {
    let scenarios: String = (1..count).map(|at| format!(r#"<bpsim:Scenario id="S{at}" inherits="S{}"/>"#, at + 1)).collect();
    format!(
        r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">{scenarios}<bpsim:Scenario id="S{count}">{entry}</bpsim:Scenario></bpsim:BPSimData>"#
    )
}

#[test]
fn bpsim_v17_a_loop_ends_at_the_default_and_a_chain_of_64_hands_its_value_down() {
    let mut p = process();
    simulate(
        &mut p.s,
        r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpsim:Scenario id="S1" name="A" inherits="S2"/><bpsim:Scenario id="S2" name="B" inherits="S1"/></bpsim:BPSimData>"#,
    );
    for id in ["S1", "S2"] {
        assert_eq!(values_of(&mut p.s, id, p.task)["time"]["from"], json!("default"));
    }
    assert_eq!(run(&mut p.s, "simulation.scenarios", json!({}))["scenarios"].as_array().unwrap().len(), 2);
    simulate(&mut p.s, &chain(64, &time_entry(p.task, 5, "min")));
    for at in 1..=64 {
        let found = values_of(&mut p.s, &format!("S{at}"), p.task);
        let from = if at == 64 { "scenario" } else { "inherited" };
        assert_eq!(found["time"], json!({"value": {"constant": 5.0, "unit": "min"}, "from": from}), "S{at}");
    }
}

#[test]
fn bpsim_v18_a_drawing_with_65_scenarios_is_kept_as_it_is() {
    let mut p = process();
    simulate(&mut p.s, &chain(65, ""));
    let before = text(doc(&p.s));
    let listed = run(&mut p.s, "simulation.scenarios", json!({}));
    let words = "This drawing's simulation is larger than DiaCraft reads. It is kept as it is.";
    assert_eq!(listed, json!({"scenarios": [], "unreadable": words}));
    let error = refused(&mut p.s, "simulation.set", json!({"ids": [p.task], "cost": 1}));
    assert!(error.contains(words), "{error}");
    assert_eq!(text(doc(&p.s)), before);
}

#[test]
fn bpsim_v21_rows_are_added_empty_after_the_last_and_a_second_call_is_no_step() {
    let mut p = process();
    let rows = |s: &mut Session, id: u32| {
        let listed = run(s, "shapedata.list", json!({"id": id, "hidden": true}));
        listed["fields"].as_array().unwrap().iter().map(|field| (field["row"].clone(), field["value"].clone())).collect::<Vec<_>>()
    };
    let (task, out) = (rows(&mut p.s, p.task), rows(&mut p.s, p.out));
    let other = drop_shape(&mut p.s, "bpmn.gateway", 8.0, 5.0);
    let answer = run(&mut p.s, "simulation.rows_add", json!({"ids": [other, p.task, p.out]}));
    assert_eq!((&answer["added"], &answer["skipped"], &answer["changed"]), (&json!(3), &json!(1), &json!(true)), "{answer}");
    let added = |names: &[&str]| names.iter().map(|name| (json!(name), json!(""))).collect::<Vec<_>>();
    assert_eq!(rows(&mut p.s, p.task), [task, added(&["BpmnProcessingTime", "BpmnFixedCost"])].concat());
    assert_eq!(rows(&mut p.s, p.out), [out, added(&["BpmnProbability"])].concat());
    let steps = p.s.history().unwrap().undo_len();
    let again = run(&mut p.s, "simulation.rows_add", json!({"ids": [other, p.task, p.out]}));
    assert_eq!((&again["added"], &again["changed"]), (&json!(0), &json!(false)), "{again}");
    assert_eq!(p.s.history().unwrap().undo_len(), steps);
    assert_eq!(run(&mut p.s, "edit.undo", json!({}))["label"], json!("Shape Data"));
}

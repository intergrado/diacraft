//! The scenarios of a drawing in an exported BPMN file.

use diacraft_bpsim::{Name, Reading, Simulation, Value, read};
use diacraft_container::xml::parse;
use diacraft_engine::{EngineError, Session};
use diacraft_sheetxml::passthrough::raw_element;
use proptest::prelude::*;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::native_common::Dir;
use crate::support::simulation::{data, scenario, simulate, text};
use crate::support::simulation_drawing::{Process, process, values_of};

/// The values of one scenario that a test gives, each left out when `None`.
#[derive(Clone, Debug)]
struct Composed {
    arrivals: Option<u32>,
    time: Option<u32>,
    cost: Option<u32>,
}

/// The text of the file of an export with `params` beside its path, and its answer.
fn exported(s: &mut Session, dir: &Dir, params: Json) -> (String, Json) {
    let path = dir.path("plan.bpmn");
    let mut asked = json!({"path": path, "drop_unread": true});
    if let (Some(asked), Some(params)) = (asked.as_object_mut(), params.as_object()) {
        asked.extend(params.clone());
    }
    let answer = run(s, "file.export", asked);
    (std::fs::read_to_string(&path).unwrap(), answer)
}

/// The id of the first element `name` of the file.
fn id_of<'a>(file: &'a str, name: &str) -> &'a str {
    let start = format!("<{name} id=\"");
    let rest = file.split_once(&start).unwrap_or_else(|| panic!("{name} in {file}")).1;
    rest.split_once('"').unwrap().0
}

/// The simulation that the file holds.
fn simulation_of(file: &str) -> Simulation {
    let from = file.find("<bpsim:BPSimData").unwrap_or_else(|| panic!("{file}"));
    let to = file.find("</bpsim:BPSimData>").unwrap() + "</bpsim:BPSimData>".len();
    let data = data(&file[from..to]);
    match read(&raw_element(&parse(data.as_bytes()).unwrap())) {
        Reading::Data(simulation) => simulation,
        other => panic!("{other:?}"),
    }
}

/// The classes of the notes of an export.
fn classes(answer: &Json) -> Vec<&str> {
    answer["written"]["notes"].as_array().unwrap().iter().map(|note| note["class"].as_str().unwrap()).collect()
}

fn drawing() -> Process {
    diacraft_engine::measure::use_bundled_fonts();
    process()
}

/// A drawing with a scenario in which the start has arrivals and the task a time and the need of Finance.
fn simulated() -> Process {
    let mut p = drawing();
    run(&mut p.s, "simulation.scenario_add", json!({"name": "Today"}));
    run(&mut p.s, "simulation.set", json!({"ids": [p.start], "arrivals": 2}));
    let needs = json!({"all": [{"resource": 2, "quantity": 1}]});
    run(&mut p.s, "simulation.set", json!({"ids": [p.task], "time": {"constant": 60, "unit": "min"}, "needs": needs}));
    p
}

#[test]
fn a_scenario_is_exported_as_the_last_relationship_in_the_ids_of_the_file_and_the_drawing_stays() {
    let mut p = simulated();
    let dir = Dir::new();
    let before = (text(doc(&p.s)), p.s.revision(), p.s.history().unwrap().undo_len());
    let (file, answer) = exported(&mut p.s, &dir, json!({}));
    assert_eq!((text(doc(&p.s)), p.s.revision(), p.s.history().unwrap().undo_len()), before);
    let after_open = file.split_once(r#"<bpmn:relationship id="relationship_bpsim" type="BPSimData">"#).unwrap_or_else(|| panic!("{file}")).1;
    let after = after_open.split_once("</bpmn:relationship>").unwrap().1;
    assert_eq!(after.trim(), "</bpmn:definitions>", "the relationship is the last child: {file}");
    let (start, task) = (id_of(&file, "bpmn:startEvent"), id_of(&file, "bpmn:task"));
    let simulation = simulation_of(&file);
    let named: Vec<&str> = simulation.elements_of("S1").collect();
    assert!(named.contains(&start) && named.contains(&task), "{named:?}: {file}");
    assert!(!named.iter().any(|name| name.starts_with("p1")), "{named:?}");
    assert!(file.contains("name=\"Simulation\""), "a role for Finance, which Responsible does not name: {file}");
    let interval = simulation.value("S1", start, Name::Interval).map(|found| found.value);
    assert!(matches!(interval, Some(Value::Interval(_))), "{interval:?}");
    assert!(!classes(&answer).iter().any(|class| class.starts_with("bpmn_write_simulation")), "{answer}");
}

#[test]
fn the_switch_off_writes_no_relationship_and_no_role_for_it() {
    let mut p = simulated();
    let (file, _) = exported(&mut p.s, &Dir::new(), json!({"simulation": false}));
    assert!(!file.contains("BPSimData") && !file.contains("name=\"Simulation\""), "{file}");
}

#[test]
fn rows_without_a_scenario_write_nothing_of_a_simulation() {
    let mut p = drawing();
    run(&mut p.s, "simulation.rows_add", json!({"ids": [p.task]}));
    run(&mut p.s, "shapedata.set", json!({"id": p.task, "row": "BpmnProcessingTime", "value": "10 min"}));
    let (file, _) = exported(&mut p.s, &Dir::new(), json!({}));
    assert!(!file.contains("BPSimData") && !file.contains("<bpmn:relationship"), "{file}");
}

#[test]
fn v22_the_values_of_the_rows_go_into_the_scenario_of_the_file_and_the_drawing_keeps_its_own() {
    let mut p = drawing();
    run(&mut p.s, "simulation.rows_add", json!({"ids": [p.task, p.out]}));
    for (id, row, value) in [(p.task, "BpmnProcessingTime", "10 min"), (p.task, "BpmnFixedCost", "4"), (p.out, "BpmnProbability", "40")] {
        run(&mut p.s, "shapedata.set", json!({"id": id, "row": row, "value": value}));
    }
    let only = r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpsim:Scenario id="S1"><bpsim:ScenarioParameters baseTimeUnit="s"/></bpsim:Scenario></bpsim:BPSimData>"#;
    simulate(&mut p.s, only);
    let before = text(doc(&p.s));
    let (file, _) = exported(&mut p.s, &Dir::new(), json!({}));
    for part in [
        r#"<bpsim:NumericParameter value="10" timeUnit="min"/>"#,
        r#"<bpsim:FixedCost><bpsim:NumericParameter value="4"/></bpsim:FixedCost>"#,
        r#"<bpsim:Probability><bpsim:FloatingParameter value="0.4"/></bpsim:Probability>"#,
    ] {
        assert!(file.contains(part), "{part} in {file}");
    }
    assert_eq!(text(doc(&p.s)), before);
}

#[test]
fn a_simulation_that_is_not_read_is_left_out_in_one_note() {
    let mut p = drawing();
    let many: String = (0..65).map(|at| format!(r#"<bpsim:Scenario id="S{at}"/>"#)).collect();
    simulate(&mut p.s, &format!(r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">{many}</bpsim:BPSimData>"#));
    let (file, answer) = exported(&mut p.s, &Dir::new(), json!({}));
    assert!(!file.contains("BPSimData"), "{file}");
    let told: Vec<&str> = classes(&answer).into_iter().filter(|class| class.starts_with("bpmn_write_simulation")).collect();
    assert_eq!(told, ["bpmn_write_simulation_too_large"], "{answer}");
}

#[test]
fn the_values_of_a_page_that_is_not_chosen_are_left_out_and_counted() {
    let mut p = simulated();
    let second = u32::try_from(run(&mut p.s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap();
    let other = run(&mut p.s, "shape.drop", json!({"master": "bpmn.task", "page": second, "x": 2.0, "y": 2.0}))["id"].clone();
    run(&mut p.s, "simulation.set", json!({"page": second, "ids": [other], "time": {"constant": 5, "unit": "min"}}));
    let (file, answer) = exported(&mut p.s, &Dir::new(), json!({"pages": [1]}));
    assert!(!file.contains(r#"value="5""#) && file.contains(r#"value="60""#), "{file}");
    assert_eq!(classes(&answer).iter().filter(|class| **class == "bpmn_write_simulation_left_out").count(), 1, "{answer}");
}

#[test]
fn an_export_over_the_file_of_an_export_asks_only_when_the_scenarios_would_go() {
    let mut p = simulated();
    let dir = Dir::new();
    let path = dir.path("plan.bpmn");
    run(&mut p.s, "file.export", json!({"path": path}));
    run(&mut p.s, "file.export", json!({"path": path}));
    match p.s.execute("file.export", &json!({"path": path, "simulation": false})) {
        Err(EngineError::RemovesUnread { lines, .. }) => assert_eq!(lines, ["1 technical detail"]),
        other => panic!("the scenarios would go: {other:?}"),
    }
}

/// The data as a file that another program wrote would leave it in the drawing, for the task `element`.
fn held_as_it_came(element: &str) -> String {
    let calendar = "BEGIN:VCALENDAR&#10;VERSION:2.0&#10;END:VCALENDAR";
    format!(
        concat!(
            r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0" xmlns:acme="urn:example:acme">"#,
            r#"<bpsim:Scenario id="base" name="Base" modified="2026-01-05T08:00:00Z"><bpsim:ScenarioParameters baseTimeUnit="hour">"#,
            r#"<bpsim:Duration><bpsim:DurationParameter value="P5D"/></bpsim:Duration></bpsim:ScenarioParameters>"#,
            r#"<bpsim:ElementParameters elementRef="{}"><bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:ResultRequest>mean</bpsim:ResultRequest>"#,
            r#"<bpsim:FloatingParameter value="0.5"/><bpsim:FloatingParameter value="0.75" validFor="night"/></bpsim:ProcessingTime></bpsim:TimeParameters>"#,
            r#"<bpsim:PriorityParameters><bpsim:Priority><bpsim:NumericParameter value="2"/></bpsim:Priority></bpsim:PriorityParameters>"#,
            r#"</bpsim:ElementParameters><bpsim:Calendar id="night" name="Night">{}</bpsim:Calendar>"#,
            r#"<bpsim:VendorExtension name="acme"><acme:colour rgb="112233"/></bpsim:VendorExtension></bpsim:Scenario></bpsim:BPSimData>"#
        ),
        element, calendar
    )
}

#[test]
fn v13_what_came_from_another_program_goes_out_with_the_edit_made_and_its_declarations() {
    let mut p = drawing();
    simulate(&mut p.s, &held_as_it_came(&format!("p1.s{}", p.task)));
    run(&mut p.s, "simulation.set", json!({"scenario": "base", "ids": [p.task], "time": {"constant": 45, "unit": "min"}}));
    let (file, _) = exported(&mut p.s, &Dir::new(), json!({}));
    assert!(file.contains(&format!(r#"elementRef="{}""#, id_of(&file, "bpmn:task"))), "{file}");
    let from = file.find("<bpsim:BPSimData").unwrap();
    let found = &file[from..file.find("</bpsim:BPSimData>").unwrap()];
    for part in [
        r#"xmlns:acme="urn:example:acme""#,
        r#"<bpsim:ResultRequest>mean</bpsim:ResultRequest><bpsim:NumericParameter value="45" timeUnit="min"/>"#,
        r#"<bpsim:FloatingParameter value="0.75" validFor="night"/>"#,
        r#"<bpsim:Priority><bpsim:NumericParameter value="2"/></bpsim:Priority>"#,
        r#"<bpsim:Calendar id="night" name="Night">"#,
        r#"<acme:colour rgb="112233"/>"#,
    ] {
        assert!(found.contains(part), "{part} in {found}");
    }
    assert!(!found.contains("modified="), "{found}");
}

#[test]
fn a_scenario_alone_is_written_even_when_no_element_has_a_value() {
    let mut p = drawing();
    simulate(&mut p.s, &scenario(""));
    let (file, _) = exported(&mut p.s, &Dir::new(), json!({}));
    assert!(file.contains(r#"<bpsim:Scenario id="S1" name="Today""#), "{file}");
}

fn composed() -> impl Strategy<Value = Composed> {
    (proptest::option::of(1_u32..1000), proptest::option::of(1_u32..10_000), proptest::option::of(0_u32..10_000))
        .prop_map(|(arrivals, time, cost)| Composed { arrivals, time, cost })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 16, ..ProptestConfig::default() })]

    /// Over three scenarios, the second of which inherits from the first: the file gives every element the values that the drawing gives it.
    #[test]
    fn composed_scenarios_say_in_the_file_what_they_say_in_the_drawing(values in proptest::collection::vec(composed(), 3)) {
        let mut p = drawing();
        let empty = concat!(
            r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpsim:Scenario id="S1" name="One"/>"#,
            r#"<bpsim:Scenario id="S2" name="Two" inherits="S1"/><bpsim:Scenario id="S3" name="Three"/></bpsim:BPSimData>"#
        );
        simulate(&mut p.s, empty);
        for (scenario, given) in ["S1", "S2", "S3"].into_iter().zip(&values) {
            if let Some(arrivals) = given.arrivals {
                run(&mut p.s, "simulation.set", json!({"scenario": scenario, "ids": [p.start], "arrivals": arrivals}));
            }
            if let Some(time) = given.time {
                run(&mut p.s, "simulation.set", json!({"scenario": scenario, "ids": [p.task], "time": {"constant": time, "unit": "min"}}));
            }
            if let Some(cost) = given.cost {
                run(&mut p.s, "simulation.set", json!({"scenario": scenario, "ids": [p.task], "cost": cost}));
            }
        }
        let (file, _) = exported(&mut p.s, &Dir::new(), json!({}));
        let simulation = simulation_of(&file);
        let (start, task) = (id_of(&file, "bpmn:startEvent"), id_of(&file, "bpmn:task"));
        for scenario in ["S1", "S2", "S3"] {
            let (first, second) = (values_of(&mut p.s, scenario, p.start), values_of(&mut p.s, scenario, p.task));
            let in_file = |element: &str, name: Name| simulation.value(scenario, element, name).map(|found| found.value);
            let arrivals = in_file(start, Name::Arrivals).map(|value| match value { Value::Arrivals(count) => u64::from(count), _ => 0 });
            prop_assert_eq!(arrivals, first["arrivals"]["value"].as_u64(), "{}: {}", scenario, file);
            let cost = in_file(task, Name::Cost).map(|value| match value { Value::Cost(cost) => cost, _ => -1.0 });
            prop_assert_eq!(cost.unwrap_or(0.0), second["cost"]["value"].as_f64().unwrap_or(0.0), "{}: {}", scenario, file);
            let time = in_file(task, Name::Time).map(|value| match value { Value::Time(timing) => format!("{:?}", timing.draw), other => format!("{other:?}") });
            let held = second["time"]["value"]["constant"].as_f64().filter(|_| second["time"]["from"] != "default");
            prop_assert_eq!(time, held.map(|minutes| format!("Constant({minutes:?})")), "{}: {}", scenario, file);
        }
    }
}

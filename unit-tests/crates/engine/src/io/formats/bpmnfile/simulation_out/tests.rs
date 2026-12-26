//! The simulation as a BPMN file carries it, with ids given by hand.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_bpsim::Key;
use diacraft_container::xml::{El, parse, write_element};
use diacraft_doc::{Cell, CellAddr, Document, RowKey, Value};
use diacraft_sheetxml::passthrough::raw_element;
use serde_json::{Value as Json, json};

use super::{IdSet, Ids, Output, Wanted, write};
use crate::Session;
use crate::bpmnfile::written::Class;

/// The ids of a file, given by hand: the reference of each key, the pages in it and what is taken.
#[derive(Default)]
struct Given {
    references: BTreeMap<String, &'static str>,
    pages: Vec<u32>,
    taken: Vec<&'static str>,
}

impl Given {
    fn new(references: &[(&str, &'static str)], pages: &[u32]) -> Given {
        let references = references.iter().map(|(key, reference)| ((*key).to_owned(), *reference)).collect();
        Given { references, pages: pages.to_vec(), taken: Vec::new() }
    }
}

impl Ids for Given {
    fn reference(&self, key: Key) -> Option<String> {
        self.references.get(&key.to_string()).map(|reference| (*reference).to_owned())
    }

    fn definitions(&self) -> String {
        "defs".to_owned()
    }

    fn holds_page(&self, page: u32) -> bool {
        self.pages.contains(&page)
    }
}

impl IdSet for Given {
    fn is_taken(&self, id: &str) -> bool {
        self.taken.contains(&id)
    }
}

fn run(s: &mut Session, command: &str, params: Json) -> Json {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// A start event (shape 1) and then a task ([`task_in`]) on the page 1, with the resources Clerk (1) and Finance (2). A test that gives values and ids by hand calls the task `p1.s2`.
fn drawing() -> Document {
    drawing_after(&[])
}

/// [`drawing`] after `commands`.
fn drawing_after(commands: &[(&str, Json)]) -> Document {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    for (master, x) in [("bpmn.start-event", 1.0), ("bpmn.task", 3.0)] {
        run(&mut s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": 3.0}));
    }
    for (command, params) in commands {
        run(&mut s, command, params.clone());
    }
    let mut doc = s.document().unwrap().clone();
    let sheet = Arc::make_mut(&mut doc.sheet);
    for (row, value) in [("BpmnResources", "Clerk;Finance"), ("BpmnResource_1", "Clerk"), ("BpmnResource_2", "Finance")] {
        let cell = Cell::constant(Value::from_text(value)).with_unit("STR");
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell).unwrap();
    }
    doc
}

/// The task of [`drawing`]. The start event is a group, whose members have the numbers after its own.
fn task_in(doc: &Document) -> u32 {
    doc.page(1).unwrap().shapes.iter().next_back().unwrap().id
}

/// `doc` with a simulation of the scenarios `scenarios`.
fn with(mut doc: Document, scenarios: &str) -> Document {
    let text = format!(
        r#"<dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="1"><dc:simulation><bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">{scenarios}</bpsim:BPSimData></dc:simulation></dc:Data>"#
    );
    doc.diacraft = Some(Arc::new(raw_element(&parse(text.as_bytes()).unwrap())));
    doc
}

fn text(el: &El) -> String {
    let mut out = Vec::new();
    write_element(&mut out, el).unwrap();
    String::from_utf8(out).unwrap()
}

fn written(output: &Output) -> String {
    text(output.relationship.as_ref().unwrap())
}

fn entry(element: &str, inside: &str) -> String {
    format!(r#"<bpsim:ElementParameters elementRef="{element}">{inside}</bpsim:ElementParameters>"#)
}

fn time(minutes: u32) -> String {
    format!(
        r#"<bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="{minutes}" timeUnit="min"/></bpsim:ProcessingTime></bpsim:TimeParameters>"#
    )
}

fn selection(expression: &str) -> String {
    format!(
        r#"<bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{expression}"/></bpsim:Selection></bpsim:ResourceParameters>"#
    )
}

/// The ids.
fn v12_ids() -> Given {
    let references =
        [("p1.s1", "start1"), ("p1.s2", "task2"), ("r1", "res1"), ("r2", "res2"), ("p1.s2.r1", "task2_perf1"), ("p1.s2.r2", "task2_role2")];
    Given::new(&references, &[1])
}

/// The scenario: that of V2 with the interval of shape 1 cleared and the needs of the third row.
fn v12_scenario() -> String {
    let count = concat!(
        r#"<bpsim:ControlParameters><bpsim:TriggerCount><bpsim:NumericParameter value="2"/></bpsim:TriggerCount>"#,
        r#"</bpsim:ControlParameters>"#
    );
    let cost = r#"<bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="3"/></bpsim:FixedCost></bpsim:CostParameters>"#;
    let resource = concat!(
        r#"<bpsim:ResourceParameters><bpsim:Quantity><bpsim:NumericParameter value="1"/></bpsim:Quantity></bpsim:ResourceParameters>"#,
        r#"<bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="10"/></bpsim:FixedCost>"#,
        r#"<bpsim:UnitCost><bpsim:FloatingParameter value="0.1"/></bpsim:UnitCost></bpsim:CostParameters>"#
    );
    format!(
        r#"<bpsim:Scenario id="S1" name="Today" vendor="DiaCraft"><bpsim:ScenarioParameters seed="1" baseTimeUnit="min" baseCurrencyUnit="USD"/>{}{}{}{}{}<bpsim:VendorExtension name="app.diacraft"><dc:scenario level="3"/></bpsim:VendorExtension></bpsim:Scenario>"#,
        entry("p1.s1", count),
        entry("p1.s2", &format!("{}{cost}", time(60))),
        entry("r1", resource),
        entry("p1.s2.r2", &selection("bpsim:getResource('r2',1)")),
        entry("p1.s2.r1", &selection("bpsim:getResource('r1',0)")),
    )
}

#[test]
fn the_relationship_of_v12_is_written_byte_for_byte() {
    let doc = with(drawing(), &v12_scenario());
    let ids = v12_ids();
    let output = write(&doc, &ids, &ids).unwrap();
    let expected = concat!(
        r#"<bpmn:relationship id="relationship_bpsim" type="BPSimData"><bpmn:extensionElements>"#,
        r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0" xmlns:dc="urn:app.diacraft:extension">"#,
        r#"<bpsim:Scenario id="S1" name="Today" vendor="DiaCraft">"#,
        r#"<bpsim:ScenarioParameters seed="1" baseTimeUnit="min" baseCurrencyUnit="USD"/>"#,
        r#"<bpsim:ElementParameters elementRef="start1"><bpsim:ControlParameters>"#,
        r#"<bpsim:InterTriggerTimer><bpsim:NumericParameter value="0" timeUnit="min"/></bpsim:InterTriggerTimer>"#,
        r#"<bpsim:TriggerCount><bpsim:NumericParameter value="2"/></bpsim:TriggerCount>"#,
        r#"</bpsim:ControlParameters></bpsim:ElementParameters>"#,
        r#"<bpsim:ElementParameters elementRef="task2">"#,
        r#"<bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="60" timeUnit="min"/></bpsim:ProcessingTime></bpsim:TimeParameters>"#,
        r#"<bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="3"/></bpsim:FixedCost></bpsim:CostParameters>"#,
        r#"</bpsim:ElementParameters>"#,
        r#"<bpsim:ElementParameters elementRef="res1">"#,
        r#"<bpsim:ResourceParameters><bpsim:Quantity><bpsim:NumericParameter value="1"/></bpsim:Quantity></bpsim:ResourceParameters>"#,
        r#"<bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="10"/></bpsim:FixedCost>"#,
        r#"<bpsim:UnitCost><bpsim:FloatingParameter value="0.1"/></bpsim:UnitCost></bpsim:CostParameters>"#,
        r#"</bpsim:ElementParameters>"#,
        r#"<bpsim:ElementParameters elementRef="task2_role2"><bpsim:ResourceParameters><bpsim:Selection>"#,
        r#"<bpsim:ExpressionParameter value="bpsim:getResource('res2',1)"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#,
        r#"<bpsim:ElementParameters elementRef="task2_perf1"><bpsim:ResourceParameters><bpsim:Selection>"#,
        r#"<bpsim:ExpressionParameter value="bpsim:getResource('res1',0)"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#,
        r#"<bpsim:VendorExtension name="app.diacraft"><dc:scenario level="3"/></bpsim:VendorExtension>"#,
        r#"</bpsim:Scenario></bpsim:BPSimData></bpmn:extensionElements>"#,
        r#"<bpmn:source>defs</bpmn:source><bpmn:target>defs</bpmn:target></bpmn:relationship>"#
    );
    assert_eq!(written(&output), expected);
    assert!(output.notes.is_empty(), "{:?}", output.notes);
}

#[test]
fn the_roles_wanted_are_those_with_an_entry() {
    let doc = with(drawing(), &v12_scenario());
    assert_eq!(Wanted::of(&doc).unwrap().roles, [(1, 2, 1), (1, 2, 2)]);
}

#[test]
fn a_drawing_with_no_scenario_writes_nothing_and_wants_no_role() {
    let ids = v12_ids();
    for doc in [drawing(), with(drawing(), "")] {
        let output = write(&doc, &ids, &ids).unwrap();
        assert!(output.relationship.is_none() && output.notes.is_empty());
        assert!(Wanted::of(&doc).is_none());
    }
}

#[test]
fn the_rows_go_into_each_scenario_that_inherits_from_none_and_the_drawing_stays() {
    let task = task_in(&drawing());
    let mut commands = vec![("simulation.rows_add", json!({"ids": [task]}))];
    for (row, value) in [("BpmnProcessingTime", "10 min"), ("BpmnFixedCost", "4")] {
        commands.push(("shapedata.set", json!({"id": task, "row": row, "value": value})));
    }
    let doc = drawing_after(&commands);
    let scenarios = r#"<bpsim:Scenario id="S1"><bpsim:ScenarioParameters baseTimeUnit="s"/></bpsim:Scenario><bpsim:Scenario id="S2" inherits="S1"/>"#;
    let doc = with(doc, scenarios);
    let before = doc.clone();
    let ids = Given::new(&[("p1.s1", "start1"), (&format!("p1.s{task}"), "task2")], &[1]);
    let output = write(&doc, &ids, &ids).unwrap();
    let found = written(&output);
    assert_eq!(found.matches(r#"value="10" timeUnit="min""#).count(), 1, "{found}");
    assert_eq!(found.matches(r#"<bpsim:FixedCost><bpsim:NumericParameter value="4"/>"#).count(), 1, "{found}");
    assert!(found.contains(r#"<bpsim:Scenario id="S2" inherits="S1"/>"#), "{found}");
    assert_eq!(doc.diacraft, before.diacraft);
}

#[test]
fn the_entries_of_a_page_that_is_not_in_the_file_are_left_out_and_counted() {
    let scenario = |id: &str| {
        let entries = [entry("p1.s2", &time(5)), entry("p9.s1", &time(1)), entry("p9.s2", &time(2))].concat();
        format!(r#"<bpsim:Scenario id="{id}">{entries}</bpsim:Scenario>"#)
    };
    let doc = with(drawing(), &[scenario("S1"), scenario("S2")].concat());
    let ids = v12_ids();
    let output = write(&doc, &ids, &ids).unwrap();
    let found = written(&output);
    assert!(!found.contains("p9"), "{found}");
    assert_eq!(found.matches(r#"elementRef="task2""#).count(), 2, "{found}");
    assert_eq!(output.notes.iter().filter(|(class, _)| *class == Class::SimulationLeftOut).count(), 2, "{:?}", output.notes);
}

#[test]
fn a_scenario_with_the_id_of_something_in_the_file_gets_another_and_what_inherits_follows() {
    let doc = with(drawing(), r#"<bpsim:Scenario id="S1"/><bpsim:Scenario id="S2" inherits="S1"/>"#);
    let mut ids = v12_ids();
    ids.taken = vec!["S1", "relationship_bpsim"];
    let found = written(&write(&doc, &ids, &ids).unwrap());
    assert!(found.contains(r#"<bpsim:Scenario id="S1_1"/><bpsim:Scenario id="S2" inherits="S1_1"/>"#), "{found}");
    assert!(found.contains(r#"<bpmn:relationship id="relationship_bpsim_1""#), "{found}");
}

#[test]
fn two_shapes_with_one_id_write_the_values_of_the_first_and_say_so() {
    let entries = [entry("p1.s1", &time(7)), entry("p1.s2", &time(9))].concat();
    let doc = with(drawing(), &format!(r#"<bpsim:Scenario id="S1">{entries}</bpsim:Scenario>"#));
    let ids = Given::new(&[("p1.s1", "one"), ("p1.s2", "one")], &[1]);
    let output = write(&doc, &ids, &ids).unwrap();
    let found = written(&output);
    assert!(found.contains(r#"value="7""#) && !found.contains(r#"value="9""#), "{found}");
    assert_eq!(output.notes, [(Class::SimulationTwice, "one".to_owned())]);
}

#[test]
fn a_simulation_that_is_not_read_is_left_out_with_one_note() {
    let many: String = (0..65).map(|at| format!(r#"<bpsim:Scenario id="S{at}"/>"#)).collect();
    let doc = with(drawing(), &many);
    let ids = v12_ids();
    let output = write(&doc, &ids, &ids).unwrap();
    assert!(output.relationship.is_none());
    assert_eq!(output.notes, [(Class::SimulationTooLarge, String::new())]);
    assert!(Wanted::of(&doc).is_none());
}

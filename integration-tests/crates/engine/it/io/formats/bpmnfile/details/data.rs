//! What data goes into a step and comes out of it: what no line shows is the step's, and what a line shows ends on the input or the output that the opened file named.

use super::after_edits::{changed, delete};
use super::*;

/// What the step `T` of V8 has for its data.
const PORTS: &str = concat!(
    r#"<bpmn:ioSpecification id="Io"><bpmn:dataInput id="In1" name="order" itemSubjectRef="Num"/><bpmn:dataInput id="In2" name="limit"/>"#,
    r#"<bpmn:dataOutput id="Out1" name="ok"/><bpmn:inputSet><bpmn:dataInputRefs>In1</bpmn:dataInputRefs><bpmn:dataInputRefs>In2</bpmn:dataInputRefs></bpmn:inputSet>"#,
    "<bpmn:outputSet><bpmn:dataOutputRefs>Out1</bpmn:dataOutputRefs></bpmn:outputSet></bpmn:ioSpecification>",
);

/// The data association that a line shows, and the two that none does.
const A1: &str = r#"<bpmn:dataInputAssociation id="A1"><bpmn:sourceRef>D</bpmn:sourceRef><bpmn:targetRef>In1</bpmn:targetRef><bpmn:transformation>upper(.)</bpmn:transformation></bpmn:dataInputAssociation>"#;
const A2: &str =
    r#"<bpmn:dataInputAssociation id="A2"><bpmn:sourceRef>Var</bpmn:sourceRef><bpmn:targetRef>In2</bpmn:targetRef></bpmn:dataInputAssociation>"#;
const A3: &str =
    r#"<bpmn:dataOutputAssociation id="A3"><bpmn:sourceRef>Out1</bpmn:sourceRef><bpmn:targetRef>Total</bpmn:targetRef></bpmn:dataOutputAssociation>"#;

/// The property of the process that `A3` goes into, and the data object that no reference shows.
const TOTAL: &str = r#"<bpmn:property id="Total" name="total" itemSubjectRef="Num"/>"#;
const LIMIT: &str = r#"<bpmn:dataObject id="Var" name="limit" itemSubjectRef="Num"/>"#;

/// The file, with a second data object `E` that no line joins to anything.
pub(in crate::io::formats::bpmnfile) fn v8() -> String {
    let inside = [
        r#"<bpmn:itemDefinition xmlns:xsd="http://www.w3.org/2001/XMLSchema" id="Num" structureRef="xsd:int"/><bpmn:process id="p" isExecutable="false">"#,
        TOTAL,
        LIMIT,
        r#"<bpmn:dataObject id="Obj"/><bpmn:dataObjectReference id="D" name="Order" dataObjectRef="Obj"/>"#,
        r#"<bpmn:dataObject id="Other"/><bpmn:dataObjectReference id="E" name="Bill" dataObjectRef="Other"/>"#,
        r#"<bpmn:userTask id="T" name="Check">"#,
        PORTS,
        A1,
        A2,
        A3,
        r#"</bpmn:userTask><bpmn:userTask id="U" name="Send"/></bpmn:process>"#,
    ];
    let boxes = [("D", 100, 20, 36, 50), ("E", 100, 250, 36, 50), ("T", 200, 100, 100, 80), ("U", 400, 100, 100, 80)];
    composed(&inside.concat(), "p", &boxes, &[("A1", [136, 60], [230, 100])])
}

/// Drops the BPMN master `master` at `at`, in inches. → its `ID`.
fn dropped(s: &mut Session, master: &str, at: [f64; 2]) -> u32 {
    let told = run(s, "shape.drop", json!({"master": format!("bpmn.{master}"), "page": 1, "x": at[0], "y": at[1]}));
    u32::try_from(told["id"].as_u64().unwrap()).unwrap()
}

/// Draws an association with one arrowhead from the shape `from` to the shape `to`. → its `ID`.
fn associated(s: &mut Session, from: u32, to: u32) -> u32 {
    // Far from every shape, so that no end is glued by the drop.
    let line = dropped(s, "association", [70.0, -5.0]);
    for (end, id) in [("begin", from), ("end", to)] {
        run(s, "connector.reconnect", json!({"page": 1, "id": line, "end": end, "target": {"id": id}}));
    }
    run(s, "shapedata.set", json!({"id": line, "row": "BpmnDirection", "value": "One"}));
    line
}

#[test]
fn v8_a_step_has_its_inputs_its_outputs_and_its_undrawn_associations_back() {
    let dir = Dir::new();
    let (mut s, told) = open(&dir, &v8());
    assert_eq!((noted(&told, "imported", "bpmn_details_left_out"), noted(&told, "imported", "bpmn_not_depicted")), (None, None));
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert_eq!(left(&answer), None);
    let said = flat(body(&file));
    for line in [r#"<bpmn:itemDefinition id="Num" structureRef="xsd:int"/>"#, TOTAL, LIMIT, PORTS, A1, A2, A3] {
        assert!(said.contains(line), "no {line} in {file}");
    }
    assert!(!said.contains("_port"), "{file}");
    assert!(file.contains(r#"xmlns:xsd="http://www.w3.org/2001/XMLSchema""#), "{file}");

    let other = Dir::new();
    let (mut again, _) = open(&other, &file);
    assert_eq!(save(&mut again, &other, "out.bpmn").0, file);
}

#[test]
fn v8_a_line_that_is_drawn_to_another_step_gets_an_input_there_and_loses_what_it_did_to_the_data() {
    let (file, answer) = changed(&v8(), |doc| {
        let params = json!({"page": 1, "id": shape_of(doc, 1, "A1"), "end": "end", "target": {"id": shape_of(doc, 1, "U")}});
        vec![("connector.reconnect", params)]
    });
    let other = flat(part(&file, "U"));
    let line = r#"<bpmn:dataInputAssociation id="A1"><bpmn:sourceRef>D</bpmn:sourceRef><bpmn:targetRef>A1_port</bpmn:targetRef></bpmn:dataInputAssociation>"#;
    assert!(other.contains(line) && other.contains(r#"<bpmn:dataInput id="A1_port"/>"#), "{other}");
    assert_eq!(left(&answer), counted(1, &["Order to Send"]));
    let task = flat(part(&file, "T"));
    assert!(task.contains(PORTS) && !file.contains("bpmn:transformation"), "{file}");
}

#[test]
fn v8_a_line_that_comes_from_other_data_still_goes_into_the_input() {
    let (file, answer) = changed(&v8(), |doc| {
        let params = json!({"page": 1, "id": shape_of(doc, 1, "A1"), "end": "begin", "target": {"id": shape_of(doc, 1, "E")}});
        vec![("connector.reconnect", params)]
    });
    let task = flat(part(&file, "T"));
    let line =
        r#"<bpmn:dataInputAssociation id="A1"><bpmn:sourceRef>E</bpmn:sourceRef><bpmn:targetRef>In1</bpmn:targetRef></bpmn:dataInputAssociation>"#;
    assert!(task.contains(line) && task.contains(PORTS), "{task}");
    assert_eq!(left(&answer), counted(1, &["Bill to Check"]));
}

#[test]
fn v8_further_data_goes_into_an_input_after_those_that_are_there() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &v8());
    let (bill, task) = (shape_of(doc(&s), 1, "E"), shape_of(doc(&s), 1, "T"));
    let line = associated(&mut s, bill, task);
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    let (port, task) = (format!("flow_1_{line}_port"), flat(part(&file, "T")));
    let inputs = format!(r#"<bpmn:dataInput id="In2" name="limit"/><bpmn:dataInput id="{port}"/><bpmn:dataOutput id="Out1" name="ok"/>"#);
    let set = format!("<bpmn:dataInputRefs>In2</bpmn:dataInputRefs><bpmn:dataInputRefs>{port}</bpmn:dataInputRefs></bpmn:inputSet>");
    assert!(task.contains(&inputs) && task.contains(&set), "{task}");
    assert!(task.contains(&format!("<bpmn:sourceRef>E</bpmn:sourceRef><bpmn:targetRef>{port}</bpmn:targetRef>")) && task.contains(A1), "{task}");
    assert_eq!(left(&answer), None);

    // The input that DiaCraft made is one of the step's in the file, and the next save makes no other.
    let other = Dir::new();
    let (mut again, _) = open(&other, &file);
    assert_eq!(save(&mut again, &other, "out.bpmn").0, file);
}

#[test]
fn v8_a_copy_of_the_step_has_inputs_of_its_own_and_its_undrawn_associations_follow() {
    let (file, answer) = changed(&v8(), |doc| vec![("shape.duplicate", json!({"page": 1, "ids": [shape_of(doc, 1, "T")]}))]);
    let said = flat(body(&file));
    let set = "<bpmn:inputSet><bpmn:dataInputRefs>In1_1</bpmn:dataInputRefs><bpmn:dataInputRefs>In2_1</bpmn:dataInputRefs></bpmn:inputSet>";
    let limit = r#"<bpmn:dataInputAssociation id="A2_1"><bpmn:sourceRef>Var</bpmn:sourceRef><bpmn:targetRef>In2_1</bpmn:targetRef></bpmn:dataInputAssociation>"#;
    let total = r#"<bpmn:dataOutputAssociation id="A3_1"><bpmn:sourceRef>Out1_1</bpmn:sourceRef><bpmn:targetRef>Total</bpmn:targetRef></bpmn:dataOutputAssociation>"#;
    for line in [PORTS, A1, A2, A3, set, limit, total] {
        assert!(said.contains(line), "no {line} in {file}");
    }
    assert_eq!(said.matches("bpmn:transformation>upper(.)").count(), 1, "the line is not copied, {file}");
    assert_eq!(left(&answer), None);
}

#[test]
fn v8_a_line_that_is_deleted_takes_its_association_alone() {
    let (file, answer) = changed(&v8(), |doc| vec![delete(doc, "A1")]);
    let said = flat(body(&file));
    assert!(said.contains(PORTS) && said.contains(A2) && said.contains(A3), "{file}");
    assert!(!said.contains(r#" id="A1""#) && !said.contains("<bpmn:targetRef>In1<"), "{file}");
    assert_eq!(left(&answer), None);
}

#[test]
fn v8_an_association_into_what_is_not_in_the_file_is_told_by_the_open() {
    let dir = Dir::new();
    let (mut s, told) = open(&dir, &v8().replace(TOTAL, ""));
    assert_eq!(noted(&told, "imported", "bpmn_details_left_out").map(|(count, _)| count), Some(1), "{told}");
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    let said = flat(body(&file));
    assert!(said.contains(PORTS) && said.contains(A2) && !said.contains(r#" id="A3""#), "{file}");
    assert_eq!(left(&answer), None);
}

/// The line comes from the first of the data, and the other goes back beside it.
#[test]
fn e7_a_line_from_several_data_names_them_all_until_it_ends_elsewhere() {
    let both = A1.replace("<bpmn:targetRef>", "<bpmn:sourceRef>E</bpmn:sourceRef><bpmn:targetRef>");
    let file = v8().replace(A1, &both);
    let dir = Dir::new();
    let (mut s, told) = open(&dir, &file);
    assert_eq!(noted(&told, "imported", "bpmn_data_association_extra_sources").map(|(count, _)| count), Some(1), "{told}");
    let (saved, answer) = save(&mut s, &dir, "out.bpmn");
    assert!(flat(body(&saved)).contains(&both), "{saved}");
    assert_eq!(left(&answer), None);

    let (saved, answer) = changed(&file, |doc| {
        let params = json!({"page": 1, "id": shape_of(doc, 1, "A1"), "end": "end", "target": {"id": shape_of(doc, 1, "U")}});
        vec![("connector.reconnect", params)]
    });
    assert!(!saved.contains("<bpmn:sourceRef>E</bpmn:sourceRef>"), "{saved}");
    assert_eq!(left(&answer), counted(1, &["Order to Send"]));
}

/// An event has its outputs and their set without a specification round them.
#[test]
fn an_event_has_a_new_output_beside_the_one_that_the_file_gave_it() {
    let inside = concat!(
        r#"<bpmn:process id="p"><bpmn:dataObject id="Obj"/><bpmn:dataObjectReference id="D" name="Order" dataObjectRef="Obj"/>"#,
        r#"<bpmn:startEvent id="S" name="Paid"><bpmn:dataOutput id="Body" name="body"/>"#,
        "<bpmn:outputSet><bpmn:dataOutputRefs>Body</bpmn:dataOutputRefs></bpmn:outputSet><bpmn:messageEventDefinition/></bpmn:startEvent></bpmn:process>",
    );
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &composed(inside, "p", &[("S", 100, 100, 36, 36), ("D", 300, 100, 36, 50)], &[]));
    let (event, order) = (shape_of(doc(&s), 1, "S"), shape_of(doc(&s), 1, "D"));
    let line = associated(&mut s, event, order);
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    let (port, start) = (format!("flow_1_{line}_port"), flat(part(&file, "S")));
    for said in [
        format!(r#"<bpmn:dataOutput id="Body" name="body"/><bpmn:dataOutput id="{port}"/>"#),
        format!("<bpmn:sourceRef>{port}</bpmn:sourceRef><bpmn:targetRef>D</bpmn:targetRef>"),
        format!("<bpmn:outputSet><bpmn:dataOutputRefs>Body</bpmn:dataOutputRefs><bpmn:dataOutputRefs>{port}</bpmn:dataOutputRefs></bpmn:outputSet>"),
    ] {
        assert!(start.contains(&said), "no {said} in {start}");
    }
    assert_eq!(left(&answer), None);
}

/// What becomes of the data on its way may be a secret.
#[test]
fn no_answer_holds_what_becomes_of_the_data() {
    let file = v8().replace("upper(.)", SECRET).replace("\"limit\"", &format!("\"{SECRET}\""));
    let dir = Dir::new();
    let (mut s, told) = open(&dir, &file);
    let (line, other) = (shape_of(doc(&s), 1, "A1"), shape_of(doc(&s), 1, "U"));
    let (kept, whole) = save(&mut s, &dir, "whole.bpmn");
    run(&mut s, "connector.reconnect", json!({"page": 1, "id": line, "end": "end", "target": {"id": other}}));
    let (less, answer) = save(&mut s, &dir, "less.bpmn");
    assert_eq!((kept.matches(SECRET).count(), less.matches(SECRET).count()), (3, 2), "{less}");
    assert_eq!(left(&answer).map(|(count, _)| count), Some(1));
    for answer in [told, whole, answer] {
        assert!(!answer.to_string().contains(SECRET), "{answer}");
    }
}

//! The root elements of a file, the names and texts that stand beside a detail, the mark that a process can be run, and an element that several shapes show.

use super::*;
use crate::draw::shapes::edit::drop_shape;

/// The values of the attribute `id` of each element `tag` of `file`.
fn ids_of(file: &str, tag: &str) -> Vec<String> {
    let start = format!("<bpmn:{tag} id=\"");
    file.split(&start).skip(1).map(|rest| rest.split('"').next().unwrap_or_default().to_owned()).collect()
}

fn set_text(s: &mut Session, element: &str, text: &str) {
    let id = shape_of(doc(s), 1, element);
    run(s, "shape.set_text", json!({"page": 1, "id": id, "text": text}));
}

/// Two pools, a message flow with a message, and an event of the second pool that waits for that message.
fn exchange(envelope: bool) -> String {
    let inside = concat!(
        r#"<bpmn:itemDefinition id="Item" structureRef="Bill"/><bpmn:message id="Msg" name="Invoice" itemRef="Item"/>"#,
        r#"<bpmn:collaboration id="Co"><bpmn:participant id="PA" name="A" processRef="pa"/><bpmn:participant id="PB" name="B" processRef="pb"/>"#,
        r#"<bpmn:messageFlow id="M1" sourceRef="TA" targetRef="TB" messageRef="Msg"/></bpmn:collaboration>"#,
        r#"<bpmn:process id="pa"><bpmn:task id="TA"/></bpmn:process>"#,
        r#"<bpmn:process id="pb"><bpmn:startEvent id="S"><bpmn:messageEventDefinition messageRef="Msg"/></bpmn:startEvent><bpmn:task id="TB"/></bpmn:process>"#
    );
    let boxes = [("PA", 0, 0, 600, 150), ("PB", 0, 250, 600, 200), ("TA", 100, 35, 100, 80), ("S", 100, 300, 36, 36), ("TB", 200, 290, 100, 80)];
    let file =
        composed(inside, "Co", &boxes, &[("M1", [150, 115], [250, 290])]).replace("bpmnElement=\"PA\"", "bpmnElement=\"PA\" isHorizontal=\"true\"");
    let file = file.replace("bpmnElement=\"PB\"", "bpmnElement=\"PB\" isHorizontal=\"true\"");
    if envelope { file.replace("bpmnElement=\"M1\"", "bpmnElement=\"M1\" messageVisibleKind=\"initiating\"") } else { file }
}

#[test]
fn v6_a_message_with_a_shape_is_written_once_and_its_name_follows_the_envelope() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &exchange(true));
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert_eq!(ids_of(&file, "message"), ["Msg"], "{file}");
    assert!(file.contains(r#"<bpmn:message id="Msg" name="Invoice" itemRef="Item"/>"#), "{file}");
    assert_eq!(file.matches(r#"messageRef="Msg""#).count(), 2, "{file}");
    assert_eq!(left(&answer), None);

    set_text(&mut s, "Msg", "Bill");
    let (file, _) = save(&mut s, &dir, "bill.bpmn");
    assert_eq!(ids_of(&file, "message"), ["Msg"], "{file}");
    // The row of the name still says what the file called it, which is DiaCraft's data.
    let message = part(&file, "Msg");
    assert!(message.starts_with(r#"<bpmn:message id="Msg" name="Bill" itemRef="Item">"#), "{file}");
    assert!(message.contains(r#"<diacraft:row name="BpmnName" value="Invoice"/>"#), "{file}");

    let envelope = shape_of(doc(&s), 1, "Msg");
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [envelope]}));
    let (file, answer) = save(&mut s, &dir, "gone.bpmn");
    assert!(file.contains(r#"<bpmn:message id="Msg" name="Invoice" itemRef="Item"/>"#), "{file}");
    assert_eq!(part(&file, "M1"), r#"<bpmn:messageFlow id="M1" sourceRef="TA" targetRef="TB"/>"#);
    assert_eq!(left(&answer), None);
}

#[test]
fn v6_a_message_flow_without_a_shape_keeps_the_name_of_its_message() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &exchange(false));
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert!(part(&file, "M1").contains(r#"messageRef="Msg""#), "{file}");
    assert_eq!(left(&answer), None);
}

/// The messages `M1`, which an event names, and `M2`, which nothing names, an error that nothing names, and a type that only `M2` names.
fn roots() -> String {
    let inside = concat!(
        r#"<bpmn:itemDefinition id="Ty" structureRef="Order"/><bpmn:message id="M1" name="One"/><bpmn:message id="M2" name="Two" itemRef="Ty"/>"#,
        r#"<bpmn:error id="E1" name="Oops" errorCode="9"/>"#,
        r#"<bpmn:process id="p"><bpmn:startEvent id="S"><bpmn:messageEventDefinition messageRef="M1"/></bpmn:startEvent><bpmn:task id="K"/></bpmn:process>"#
    );
    composed(inside, "p", &[("S", 100, 100, 36, 36), ("K", 200, 80, 100, 80)], &[])
}

fn has_all_four(file: &str) -> bool {
    ids_of(file, "message").len() == 2 && ids_of(file, "error") == ["E1"] && ids_of(file, "itemDefinition") == ["Ty"]
}

#[test]
fn v10_the_document_holds_what_nothing_names_and_a_message_goes_with_its_event() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &roots());
    let (file, _) = save(&mut s, &dir, "all.bpmn");
    assert!(has_all_four(&file), "{file}");

    let event = shape_of(doc(&s), 1, "S");
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [event]}));
    let (file, answer) = save(&mut s, &dir, "without.bpmn");
    assert_eq!(ids_of(&file, "message"), ["M2"], "{file}");
    assert!(ids_of(&file, "error") == ["E1"] && ids_of(&file, "itemDefinition") == ["Ty"], "{file}");
    assert_eq!(left(&answer), None);

    run(&mut s, "edit.undo", json!({}));
    let (file, _) = save(&mut s, &dir, "undone.bpmn");
    assert!(has_all_four(&file), "{file}");

    let page = run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap();
    run(&mut s, "shape.drop", json!({"master": "bpmn.task", "page": page, "x": 3, "y": 4}));
    run(&mut s, "file.export", json!({"path": dir.path("two.bpmn"), "pages": [page]}));
    let file = String::from_utf8(dir.read("two.bpmn")).unwrap();
    assert_eq!(ids_of(&file, "message"), ["M2"], "{file}");
    assert!(ids_of(&file, "error") == ["E1"] && ids_of(&file, "itemDefinition") == ["Ty"], "{file}");
}

/// With every shape gone, the root elements of the drawing are written with the next process that is drawn.
#[test]
fn e12_what_the_document_holds_is_written_with_the_next_process_drawn() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &roots());
    let shapes = [shape_of(doc(&s), 1, "S"), shape_of(doc(&s), 1, "K")];
    run(&mut s, "shape.delete", json!({"page": 1, "ids": shapes}));
    drop_shape(&mut s, "bpmn.task", 3.0, 4.0);
    let (file, _) = save(&mut s, &dir, "out.bpmn");
    assert_eq!(ids_of(&file, "message"), ["M2"], "{file}");
    assert!(ids_of(&file, "error") == ["E1"] && ids_of(&file, "itemDefinition") == ["Ty"], "{file}");
}

/// Two planes show one process, and both shapes of an element have its details.
#[test]
fn e5_both_shapes_of_one_element_have_its_details() {
    let inside = concat!(
        r#"<bpmn:message id="Msg" name="Go"/>"#,
        r#"<bpmn:process id="p"><bpmn:startEvent id="S"><bpmn:messageEventDefinition messageRef="Msg"/></bpmn:startEvent></bpmn:process>"#
    );
    let file = composed(inside, "p", &[("S", 100, 100, 36, 36)], &[]);
    let second = concat!(
        r#"<bpmndi:BPMNDiagram id="Dia2"><bpmndi:BPMNPlane id="Pla2" bpmnElement="p"><bpmndi:BPMNShape id="S2_di" bpmnElement="S">"#,
        r#"<dc:Bounds x="100" y="100" width="36" height="36"/></bpmndi:BPMNShape></bpmndi:BPMNPlane></bpmndi:BPMNDiagram></bpmn:definitions>"#
    );
    let file = file.replace("</bpmn:definitions>", second);
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &file);
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert_eq!(file.matches(r#"messageRef="Msg""#).count(), 2, "{file}");
    assert_eq!(ids_of(&file, "message"), ["Msg"], "{file}");
    assert_eq!(left(&answer), None);
}

/// A condition that is pasted into another drawing has its text and its own type, and the language of its old file does not come along.
#[test]
fn e11_a_pasted_condition_does_not_bring_the_language_of_its_old_file() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, V1);
    let shapes = ["G", "W", "F2"].map(|element| shape_of(doc(&s), 1, element));
    run(&mut s, "edit.copy", json!({"page": 1, "ids": shapes}));
    let (file, _) = save(&mut pasted_beside(&s, "file.new", json!({})), &dir, "out.bpmn");
    assert!(file.contains("total &gt; 100") && file.contains(r#"evaluatesToTypeRef="ty:Flag""#), "{file}");
    assert!(!file.contains("expressionLanguage"), "{file}");
}

/// The files: a diagram and a process with a name each, a link with a name, a documentation with markup, two documentations of one task, and a condition of no type beside a
/// data object with a name.
pub(in crate::io::formats::bpmnfile) fn v11() -> [String; 5] {
    let task = [("K", 100, 80, 100, 80)];
    let page = composed(r#"<bpmn:process id="p" name="Ship an order"><bpmn:task id="K"/></bpmn:process>"#, "p", &task, &[]);
    let link = r#"<bpmn:process id="p"><bpmn:intermediateThrowEvent id="L" name="To B"><bpmn:linkEventDefinition name="B"/></bpmn:intermediateThrowEvent></bpmn:process>"#;
    let markup = concat!(
        r#"<bpmn:process id="p"><bpmn:task id="K" name="Call"><bpmn:documentation id="Doc" textFormat="text/html"><xhtml:p>Call <xhtml:b>first</xhtml:b></xhtml:p>"#,
        "</bpmn:documentation></bpmn:task></bpmn:process>"
    );
    let twice = concat!(
        r#"<bpmn:process id="p"><bpmn:task id="K"><bpmn:documentation id="D1">One</bpmn:documentation>"#,
        r#"<bpmn:documentation id="D2">Two</bpmn:documentation></bpmn:task></bpmn:process>"#
    );
    let informal = concat!(
        r#"<bpmn:process id="p"><bpmn:task id="A"/><bpmn:task id="B"/>"#,
        r#"<bpmn:sequenceFlow id="F" sourceRef="A" targetRef="B"><bpmn:conditionExpression>ask the boss</bpmn:conditionExpression></bpmn:sequenceFlow>"#,
        r#"<bpmn:dataObject id="Obj" name="Order"/><bpmn:dataObjectReference id="D" name="Order" dataObjectRef="Obj"/></bpmn:process>"#
    );
    let boxes = [("A", 0, 80, 100, 80), ("B", 200, 80, 100, 80), ("D", 100, 200, 36, 50)];
    [
        page.replace(r#"id="Dia""#, r#"id="Dia" name="Overview""#),
        composed(link, "p", &[("L", 100, 100, 36, 36)], &[]),
        composed(markup, "p", &task, &[]),
        composed(twice, "p", &task, &[]),
        composed(informal, "p", &boxes, &[("F", [100, 120], [200, 120])]),
    ]
}

/// The page is the diagram's, the process has a name of its own, and both follow a rename of the page.
#[test]
fn v11_a_page_renamed_names_the_process_and_the_diagram() {
    let [file, ..] = v11();
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &file);
    assert_eq!(&*doc(&s).page(1).unwrap().name, "Overview");
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert!(part(&file, "p").contains(r#" name="Ship an order""#) && file.contains(r#"name="Overview""#), "{file}");
    assert_eq!(left(&answer), None);
    run(&mut s, "page.rename", json!({"id": 1, "name": "Returns"}));
    let (file, answer) = save(&mut s, &dir, "renamed.bpmn");
    assert!(part(&file, "p").contains(r#" name="Returns""#) && !file.contains("Ship an order"), "{file}");
    assert_eq!(left(&answer), None);
}

#[test]
fn v11_the_name_of_a_link_follows_the_text_of_its_event() {
    let [_, file, ..] = v11();
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &file);
    let (file, _) = save(&mut s, &dir, "out.bpmn");
    assert!(file.contains(r#"<bpmn:linkEventDefinition id="L_definition" name="B"/>"#), "{file}");
    set_text(&mut s, "L", "To C");
    let (file, _) = save(&mut s, &dir, "renamed.bpmn");
    assert!(file.contains(r#"<bpmn:linkEventDefinition id="L_definition" name="To C"/>"#), "{file}");
}

#[test]
fn v11_markup_of_a_documentation_stays_while_its_text_is_unchanged() {
    let [_, _, file, ..] = v11();
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &file);
    let task = shape_of(doc(&s), 1, "K");
    let sheet = &doc(&s).page(1).unwrap().shapes.walk().find(|(shape, _)| shape.id == task).unwrap().0.sheet;
    let row = sheet.section(&SectionKey::new("Property", None)).unwrap().row(&RowKey::name("BpmnDocumentation")).unwrap();
    assert_eq!(row.cells.get("Value").unwrap().value.as_ref().unwrap().text(), "Call first");
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert!(file.contains(r#"id="Doc""#) && file.contains(r#"textFormat="text/html""#) && file.contains(":b>first</"), "{file}");
    assert_eq!(left(&answer), None);
    run(&mut s, "shapedata.set", json!({"id": task, "row": "BpmnDocumentation", "value": "Call later"}));
    let (file, answer) = save(&mut s, &dir, "changed.bpmn");
    assert!(file.contains("<bpmn:documentation>Call later</bpmn:documentation>") && !file.contains("textFormat"), "{file}");
    assert_eq!(left(&answer), counted(1, &["Call"]));
}

#[test]
fn v11_two_documentations_are_one_row_and_two_elements_again() {
    let [_, _, _, file, _] = v11();
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &file);
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert_eq!(ids_of(&file, "documentation"), ["D1", "D2"], "{file}");
    assert!(file.contains(">One</bpmn:documentation>") && file.contains(">Two</bpmn:documentation>"), "{file}");
    assert_eq!(left(&answer), None);
}

#[test]
fn v11_a_condition_of_no_type_stays_informal_and_a_data_object_keeps_its_name() {
    let [.., file] = v11();
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &file);
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert!(file.contains(r#"xsi:type="bpmn:tExpression">ask the boss</bpmn:conditionExpression>"#), "{file}");
    // The object keeps the id that it had, as its name does.
    assert!(file.contains(r#"<bpmn:dataObject id="Obj" name="Order"/>"#), "{file}");
    assert_eq!(left(&answer), None);
    set_text(&mut s, "D", "Bill");
    let (file, _) = save(&mut s, &dir, "renamed.bpmn");
    assert!(file.contains(r#"<bpmn:dataObject id="Obj"/>"#), "{file}");
}

/// The pool A, whose process is marked, and the pool B, whose process is not.
pub(in crate::io::formats::bpmnfile) fn pools() -> String {
    let inside = concat!(
        r#"<bpmn:collaboration id="Co"><bpmn:participant id="PA" name="A" processRef="pa"/><bpmn:participant id="PB" name="B" processRef="pb"/></bpmn:collaboration>"#,
        r#"<bpmn:process id="pa" isExecutable="true" isClosed="true"><bpmn:task id="TA"/></bpmn:process><bpmn:process id="pb"><bpmn:task id="TB"/></bpmn:process>"#
    );
    let boxes = [("PA", 0, 0, 600, 150), ("PB", 0, 250, 600, 200), ("TA", 100, 35, 100, 80), ("TB", 100, 290, 100, 80)];
    let file = composed(inside, "Co", &boxes, &[]).replace("bpmnElement=\"PA\"", "bpmnElement=\"PA\" isHorizontal=\"true\"");
    file.replace("bpmnElement=\"PB\"", "bpmnElement=\"PB\" isHorizontal=\"true\"")
}

/// The start tags of the processes of `file`.
fn processes(file: &str) -> Vec<String> {
    file.split("<bpmn:process ").skip(1).map(|rest| rest.split('>').next().unwrap_or_default().trim_end_matches('/').to_owned()).collect()
}

#[test]
fn v13_each_process_has_its_own_mark_and_a_copy_of_a_pool_has_the_mark() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &pools());
    let (file, _) = save(&mut s, &dir, "out.bpmn");
    let found = processes(&file);
    assert_eq!(found, [r#"id="pa" isExecutable="true" isClosed="true""#, r#"id="pb" isExecutable="false""#], "{file}");

    let frame = shape_of(doc(&s), 1, "PA");
    run(&mut s, "shape.duplicate", json!({"page": 1, "ids": [frame]}));
    let (file, _) = save(&mut s, &dir, "copy.bpmn");
    let marked = processes(&file).into_iter().filter(|start| start.contains(r#"isExecutable="true""#)).count();
    assert_eq!((processes(&file).len(), marked), (3, 2), "{file}");
    assert_eq!(ids_of(&file, "process").iter().filter(|id| *id == "pa").count(), 1, "{file}");
}

/// A marked pool that is emptied keeps its process when its frame keeps the id.
#[test]
fn e9_an_emptied_marked_pool_keeps_its_marked_process() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &pools());
    let task = shape_of(doc(&s), 1, "TA");
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [task]}));
    let (file, _) = save(&mut s, &dir, "out.bpmn");
    assert!(processes(&file).contains(&r#"id="pa" isExecutable="true" isClosed="true""#.to_owned()), "{file}");
}

#[test]
fn v13_a_new_pool_and_a_new_page_have_no_mark_and_a_page_whose_shapes_go_into_a_pool_says_so() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, V1);
    let page = run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap();
    run(&mut s, "shape.drop", json!({"master": "bpmn.task", "page": page, "x": 3, "y": 4}));
    let (file, _) = save(&mut s, &dir, "two.bpmn");
    let found = processes(&file);
    assert_eq!(found.len(), 2, "{file}");
    assert!(found[0].contains(r#"isExecutable="true""#) && found[1].contains(r#"isExecutable="false""#), "{found:?}");

    let (mut s, _) = open(&dir, V1);
    let nodes = ["S", "G", "W", "T"].map(|element| shape_of(doc(&s), 1, element));
    let frame = drop_shape(&mut s, "bpmn.pool", 5.0, 5.0);
    let structures = run(&mut s, "swimlane.info", json!({"page": 1}));
    let structures = structures["structures"].as_array().unwrap();
    let structure = structures.iter().find(|structure| structure["frame"] == frame).unwrap();
    let lane = structure["lanes"][0]["id"].as_u64().unwrap();
    run(&mut s, "container.add_member", json!({"page": 1, "ids": nodes, "container": lane}));
    let (file, answer) = save(&mut s, &dir, "pool.bpmn");
    assert!(!ids_of(&file, "process").contains(&"Proc".to_owned()), "{file}");
    assert!(processes(&file).iter().all(|start| start.contains(r#"isExecutable="false""#)), "{file}");
    assert_eq!(left(&answer), counted(1, &["Page-1"]));
}

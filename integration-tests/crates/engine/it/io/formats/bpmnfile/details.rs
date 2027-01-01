//! What a drawing keeps of the technical details of a BPMN file, the values that no shape shows, and what a save writes of them.
//! Every value that nobody may read is [`SECRET`].

mod after_edits;
mod calls;
mod copies;
pub(super) mod data;
mod many;
mod roles;
pub(super) mod roots;

use diacraft_doc::{Document, RowKey, SectionKey, Sheet};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::settings::{SECRET, element, key, keys, row_of, rows, text};
use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::native_common::Dir;

/// The file.
pub(crate) const V1: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:pay="http://example.com/pay" xmlns:ty="http://example.com/types" id="Defs" targetNamespace="http://example.com/pay" expressionLanguage="http://www.w3.org/TR/xpath20/">
  <bpmn:import namespace="http://example.com/types" location="types.xsd" importType="http://www.w3.org/2001/XMLSchema"/>
  <bpmn:itemDefinition id="Item" structureRef="ty:Order"/>
  <bpmn:message id="Msg" name="Order paid" itemRef="pay:Item"/>
  <bpmn:process id="Proc" name="Ship an order" isExecutable="true">
    <bpmn:startEvent id="S" name="Paid">
      <bpmn:outgoing>F1</bpmn:outgoing>
      <bpmn:messageEventDefinition messageRef="pay:Msg"/>
    </bpmn:startEvent>
    <bpmn:exclusiveGateway id="G" gatewayDirection="Diverging" default="F3">
      <bpmn:incoming>F1</bpmn:incoming>
      <bpmn:outgoing>F2</bpmn:outgoing>
      <bpmn:outgoing>F3</bpmn:outgoing>
    </bpmn:exclusiveGateway>
    <bpmn:intermediateCatchEvent id="W" name="Wait">
      <bpmn:incoming>F2</bpmn:incoming>
      <bpmn:outgoing>F4</bpmn:outgoing>
      <bpmn:timerEventDefinition>
        <bpmn:timeDate xsi:type="bpmn:tFormalExpression">2027-03-01T08:00:00Z</bpmn:timeDate>
      </bpmn:timerEventDefinition>
    </bpmn:intermediateCatchEvent>
    <bpmn:serviceTask id="T" name="Ship" implementation="http://example.com/ship">
      <bpmn:incoming>F3</bpmn:incoming>
      <bpmn:incoming>F4</bpmn:incoming>
    </bpmn:serviceTask>
    <bpmn:sequenceFlow id="F1" sourceRef="S" targetRef="G"/>
    <bpmn:sequenceFlow id="F2" sourceRef="G" targetRef="W">
      <bpmn:conditionExpression xsi:type="bpmn:tFormalExpression" evaluatesToTypeRef="ty:Flag">total &gt; 100</bpmn:conditionExpression>
    </bpmn:sequenceFlow>
    <bpmn:sequenceFlow id="F3" sourceRef="G" targetRef="T"/>
    <bpmn:sequenceFlow id="F4" sourceRef="W" targetRef="T"/>
  </bpmn:process>
  <bpmndi:BPMNDiagram id="Dia">
    <bpmndi:BPMNPlane id="Pla" bpmnElement="Proc">
      <bpmndi:BPMNShape id="S_1" bpmnElement="S"><dc:Bounds x="100" y="122" width="36" height="36"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="G_1" bpmnElement="G" isMarkerVisible="true"><dc:Bounds x="190" y="115" width="50" height="50"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="W_1" bpmnElement="W"><dc:Bounds x="290" y="22" width="36" height="36"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="T_1" bpmnElement="T"><dc:Bounds x="380" y="100" width="100" height="80"/></bpmndi:BPMNShape>
      <bpmndi:BPMNEdge id="F1_1" bpmnElement="F1"><di:waypoint x="136" y="140"/><di:waypoint x="190" y="140"/></bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="F2_1" bpmnElement="F2"><di:waypoint x="215" y="115"/><di:waypoint x="215" y="40"/><di:waypoint x="290" y="40"/></bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="F3_1" bpmnElement="F3"><di:waypoint x="240" y="140"/><di:waypoint x="380" y="140"/></bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="F4_1" bpmnElement="F4"><di:waypoint x="326" y="40"/><di:waypoint x="430" y="40"/><di:waypoint x="430" y="100"/></bpmndi:BPMNEdge>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>
"##;

/// What a save of the drawing writes, its root and its diagram left out.
const V1_SAVED: &str = concat!(
    r#"  <bpmn:import namespace="http://example.com/types" location="types.xsd" importType="http://www.w3.org/2001/XMLSchema"/>"#,
    "\n",
    r#"  <bpmn:itemDefinition id="Item" structureRef="ty:Order"/>"#,
    "\n",
    r#"  <bpmn:message id="Msg" name="Order paid" itemRef="Item"/>"#,
    "\n",
    r#"  <bpmn:process id="Proc" name="Ship an order" isExecutable="true">"#,
    "\n",
    r#"    <bpmn:startEvent id="S" name="Paid">"#,
    "\n      <bpmn:outgoing>F1</bpmn:outgoing>\n",
    r#"      <bpmn:messageEventDefinition id="S_definition" messageRef="Msg"/>"#,
    "\n    </bpmn:startEvent>\n",
    r#"    <bpmn:exclusiveGateway id="G" default="F3" gatewayDirection="Diverging">"#,
    "\n      <bpmn:incoming>F1</bpmn:incoming>\n      <bpmn:outgoing>F2</bpmn:outgoing>\n      <bpmn:outgoing>F3</bpmn:outgoing>\n",
    "    </bpmn:exclusiveGateway>\n",
    r#"    <bpmn:intermediateCatchEvent id="W" name="Wait">"#,
    "\n      <bpmn:incoming>F2</bpmn:incoming>\n      <bpmn:outgoing>F4</bpmn:outgoing>\n",
    r#"      <bpmn:timerEventDefinition id="W_definition">"#,
    "\n",
    r#"        <bpmn:timeDate xsi:type="bpmn:tFormalExpression">2027-03-01T08:00:00Z</bpmn:timeDate>"#,
    "\n      </bpmn:timerEventDefinition>\n    </bpmn:intermediateCatchEvent>\n",
    r#"    <bpmn:serviceTask id="T" name="Ship" implementation="http://example.com/ship">"#,
    "\n      <bpmn:incoming>F3</bpmn:incoming>\n      <bpmn:incoming>F4</bpmn:incoming>\n    </bpmn:serviceTask>\n",
    r#"    <bpmn:sequenceFlow id="F1" sourceRef="S" targetRef="G"/>"#,
    "\n",
    r#"    <bpmn:sequenceFlow id="F2" sourceRef="G" targetRef="W">"#,
    "\n",
    r#"      <bpmn:conditionExpression xsi:type="bpmn:tFormalExpression" evaluatesToTypeRef="ty:Flag">total &gt; 100</bpmn:conditionExpression>"#,
    "\n    </bpmn:sequenceFlow>\n",
    r#"    <bpmn:sequenceFlow id="F3" sourceRef="G" targetRef="T"/>"#,
    "\n",
    r#"    <bpmn:sequenceFlow id="F4" sourceRef="W" targetRef="T"/>"#,
    "\n  </bpmn:process>\n",
);

/// A file of the namespace `urn:t` whose root elements and processes are `inside`, and whose one plane is over `over` with a box for each of `boxes`, `(id, x, y, width, height)`, and a
/// straight line for each of `lines`, `(id, from, to)`.
fn composed(inside: &str, over: &str, boxes: &[(&str, i32, i32, i32, i32)], lines: &[(&str, [i32; 2], [i32; 2])]) -> String {
    let head = concat!(
        r#"<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" "#,
        r#"xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" "#,
        r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xhtml="http://www.w3.org/1999/xhtml" targetNamespace="urn:t">"#
    );
    let shapes: String = boxes
        .iter()
        .map(|(id, x, y, width, height)| {
            format!(r#"<bpmndi:BPMNShape id="{id}_di" bpmnElement="{id}"><dc:Bounds x="{x}" y="{y}" width="{width}" height="{height}"/></bpmndi:BPMNShape>"#)
        })
        .collect();
    let edges: String = lines
        .iter()
        .map(|(id, [from_x, from_y], [to_x, to_y])| {
            let points = format!(r#"<di:waypoint x="{from_x}" y="{from_y}"/><di:waypoint x="{to_x}" y="{to_y}"/>"#);
            format!(r#"<bpmndi:BPMNEdge id="{id}_di" bpmnElement="{id}">{points}</bpmndi:BPMNEdge>"#)
        })
        .collect();
    let plane = format!(
        r#"<bpmndi:BPMNDiagram id="Dia"><bpmndi:BPMNPlane id="Pla" bpmnElement="{over}">{shapes}{edges}</bpmndi:BPMNPlane></bpmndi:BPMNDiagram>"#
    );
    format!("{head}{inside}{plane}</bpmn:definitions>")
}

/// A session that has opened `file` as a BPMN file, and the answer.
pub(super) fn open(dir: &Dir, file: &str) -> (Session, Json) {
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({"path": dir.write("m.bpmn", file.as_bytes())}));
    (s, answer)
}

/// Saves the drawing of `s` as the BPMN file `name`. → the file's text and the answer.
fn save(s: &mut Session, dir: &Dir, name: &str) -> (String, Json) {
    let answer = run(s, "file.save_as", json!({"path": dir.path(name)}));
    (String::from_utf8(dir.read(name)).unwrap(), answer)
}

/// Another session, whose drawing is the one that `command` opens or starts, with the clipboard of `from` pasted into it: a copy goes from drawing to drawing, and leaves the clipboard of a
/// session that opens another one.
#[track_caller]
fn pasted_beside(from: &Session, command: &str, params: Json) -> Session {
    let mut other = Session::isolated();
    run(&mut other, command, params);
    assert!(other.take_copy_from(from).unwrap(), "there is a copy to take");
    run(&mut other, "edit.paste", json!({}));
    other
}

/// The note of the class `class` in `answer[of]`, which is `imported` or `written`: its count and its cases.
pub(super) fn noted(answer: &Json, of: &str, class: &str) -> Option<(u64, Vec<String>)> {
    let note = answer[of]["notes"].as_array()?.iter().find(|note| note["class"] == class)?;
    let cases = note["cases"].as_array().map(|all| all.iter().filter_map(Json::as_str).map(str::to_owned).collect()).unwrap_or_default();
    Some((note["count"].as_u64()?, cases))
}

/// The technical details that a save did not write, as `(count, names)`.
pub(super) fn left(answer: &Json) -> Option<(u64, Vec<String>)> {
    noted(answer, "written", "bpmn_write_details_left_out")
}

/// The count of the technical details that a save wrote.
pub(super) fn written(answer: &Json) -> u64 {
    noted(answer, "written", "bpmn_write_details_written").map_or(0, |(count, _)| count)
}

fn counted(count: u64, names: &[&str]) -> Option<(u64, Vec<String>)> {
    Some((count, names.iter().map(|name| (*name).to_owned()).collect()))
}

/// What stands between the root's start tag and the diagrams of `file`.
#[track_caller]
fn body(file: &str) -> &str {
    let after_root =
        file.split_once("<bpmn:definitions ").and_then(|(_, rest)| rest.split_once(">\n")).unwrap_or_else(|| panic!("no root in {file}")).1;
    after_root.split_once("  <bpmndi:BPMNDiagram ").unwrap_or_else(|| panic!("no diagram in {file}")).0
}

/// The text of `file` from the start tag of the element called `id` to the end tag of its kind, or the one tag of an empty element.
#[track_caller]
fn part<'a>(file: &'a str, id: &str) -> &'a str {
    let mark = format!(" id=\"{id}\"");
    let at = file.find(&mark).unwrap_or_else(|| panic!("no {id} in {file}"));
    let start = file[..at].rfind('<').unwrap_or_default();
    let name = file[start + 1..].split(|c: char| c.is_whitespace() || c == '>' || c == '/').next().unwrap_or_default();
    let tag_end = start + file[start..].find('>').unwrap_or_default() + 1;
    if file[..tag_end].ends_with("/>") {
        return &file[start..tag_end];
    }
    let end = format!("</{name}>");
    let to = tag_end + file[tag_end..].find(&end).unwrap_or_else(|| panic!("no {end} in {file}")) + end.len();
    &file[start..to]
}

/// `text` in one line, with no blank between the lines that a save makes.
fn flat(text: &str) -> String {
    text.lines().map(str::trim).collect()
}

/// The shape of page `page` that the file called `element` by.
#[track_caller]
pub(super) fn shape_of(doc: &Document, page: u32, element: &str) -> u32 {
    let id = |sheet: &Sheet| {
        let section = sheet.section(&SectionKey::new("Property", None))?;
        Some(section.row(&RowKey::name("BpmnId"))?.cells.get("Value")?.value.as_ref()?.text().to_owned())
    };
    let shapes = &doc.page(page).unwrap_or_else(|| panic!("no page {page}")).shapes;
    let found = shapes.walk().find(|(shape, _)| id(&shape.sheet).as_deref() == Some(element));
    found.unwrap_or_else(|| panic!("no {element}")).0.id
}

/// The entry of the key `key`, as text.
#[track_caller]
fn entry_of(doc: &Document, key: &str) -> String {
    let mark = format!("key=\"{key}\"");
    let all = text(doc);
    let at = all.find(&mark).unwrap_or_else(|| panic!("no entry {key} in {all}"));
    let start = all[..at].rfind("<entry ").unwrap_or_default();
    let end = start + all[start..].find("</entry>").unwrap_or_else(|| panic!("no end of {key}")) + "</entry>".len();
    all[start..end].to_owned()
}

/// The key that the `names` of the entry `of` lead `id` to.
#[track_caller]
fn named_by(doc: &Document, of: &str, id: &str) -> String {
    let entry = entry_of(doc, of);
    let mark = format!("<names id=\"{id}\" entry=\"");
    let rest = entry.split_once(&mark).unwrap_or_else(|| panic!("no {id} in {entry}")).1;
    rest.split_once('"').unwrap().0.to_owned()
}

#[test]
fn v1_a_save_writes_every_detail_back_byte_for_byte_and_again() {
    let dir = Dir::new();
    let (mut s, told) = open(&dir, V1);
    assert_eq!(noted(&told, "imported", "bpmn_details_kept"), counted(11, &[]));
    assert_eq!(noted(&told, "imported", "bpmn_details_left_out"), None);

    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert_eq!(body(&file), V1_SAVED);
    let root = file.lines().find(|line| line.starts_with("<bpmn:definitions ")).unwrap();
    assert!(root.contains(r#" expressionLanguage="http://www.w3.org/TR/xpath20/">"#), "{root}");
    assert!(root.contains(r#"xmlns:ty="http://example.com/types""#) && !root.contains("xmlns:pay"), "{root}");
    assert_eq!(written(&answer), 11, "{answer}");
    assert_eq!(left(&answer), None);
    assert_eq!(noted(&answer, "written", "bpmn_write_settings_written"), None);

    // The root's name is the drawing's Title, which is the name of the file that was opened, so the second round opens under the same name.
    let other = Dir::new();
    let (mut again, _) = open(&other, &file);
    let (second, _) = save(&mut again, &other, "out.bpmn");
    assert_eq!(second, file);
}

#[test]
fn v2_each_holder_has_a_row_and_the_drawing_the_entries_of_the_file() {
    let dir = Dir::new();
    let (s, _) = open(&dir, V1);
    let drawing = doc(&s);
    let [start, gateway, wait, task, flow] = ["S", "G", "W", "T", "F2"].map(|element| shape_of(drawing, 1, element));
    let mut holders: Vec<String> = rows(drawing).into_iter().map(|(holder, _)| holder).collect();
    holders.sort();
    let mut expected: Vec<String> =
        [start, gateway, wait, task, flow].iter().map(|id| format!("p1.s{id}")).chain(["d".to_owned(), "p1".to_owned()]).collect();
    expected.sort();
    assert_eq!(holders, expected);
    assert_eq!(keys(drawing).len(), 9, "{}", text(drawing));

    let starts = key(drawing, 1, start).unwrap();
    let held = entry_of(drawing, &starts);
    assert!(held.contains(r#"<part of="definition" n="1" kind="Message"><details messageRef="Msg"/></part>"#), "{held}");
    let message = named_by(drawing, &starts, "Msg");
    let held = entry_of(drawing, &message);
    let root = r#"<part of="root"><details><bpmn:message xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" id="Msg" name="Order paid" itemRef="Item"/></details></part>"#;
    assert!(held.contains(root), "{held}");
    let kind = entry_of(drawing, &named_by(drawing, &message, "Item"));
    assert!(kind.contains(r#"<bpmn:itemDefinition "#) && kind.contains(r#"structureRef="ty:Order""#), "{kind}");

    let page = row_of(&drawing.page(1).unwrap().sheet, "bpmn_settings").unwrap();
    let held = entry_of(drawing, &page);
    assert!(held.contains(r#"beside="Page-1""#), "{held}");
    assert!(held.contains(r#"<details name="Ship an order" isExecutable="true"/>"#), "{held}");
    let held = entry_of(drawing, &key(drawing, 1, task).unwrap());
    assert!(held.contains(r#"was="serviceTask""#), "{held}");

    let shape = drawing.page(1).unwrap().shapes.walk().find(|(shape, _)| shape.id == flow).unwrap().0;
    assert_eq!(row_of(&shape.sheet, "bpmn_condition").as_deref(), Some("total > 100"));
    let held = entry_of(drawing, &key(drawing, 1, flow).unwrap());
    assert!(held.contains(r#"evaluatesToTypeRef="ty:Flag""#) && !held.contains("total"), "{held}");
}

/// V1 through every kind of drawing file: the rows and the entries are what they were.
#[test]
fn v1_the_entries_go_through_every_kind_of_file() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, V1);
    let (mut before, entries) = (rows(doc(&s)), text(doc(&s)));
    before.sort();
    for name in ["a.diacraft", "a.vsdx", "a.odg"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": dir.path(name)}));
        let mut after = rows(doc(&again));
        after.sort();
        assert_eq!((after, text(doc(&again))), (before.clone(), entries.clone()), "{name}");
    }
}

#[test]
fn a_drawing_that_no_bpmn_file_made_has_no_entry_and_a_save_says_nothing_of_details() {
    let dir = Dir::new();
    let mut s = crate::blank_session();
    run(&mut s, "shape.drop", json!({"master": "bpmn.task", "page": 1, "x": 3, "y": 4}));
    assert_eq!(rows(doc(&s)), Vec::new());
    assert!(element(doc(&s)).is_none());
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert_eq!((written(&answer), left(&answer)), (0, None), "{answer}");
    assert!(file.contains(r#"isExecutable="false""#), "{file}");
    assert!(element(doc(&s)).is_none());
}

/// A shape with more parts of settings than an entry is fitted with, and no detail, keeps its message of settings and is told of no detail.
#[test]
fn a_shape_past_the_most_parts_of_settings_is_told_of_no_detail() {
    let mut s = super::settings_round::drawing_of(super::settings::opening::FILE);
    let drawing = doc(&s);
    let task = shape_of(drawing, 1, "T");
    let task_key = key(drawing, 1, task).unwrap();
    let many: String = (0..65).map(|at| format!(r#"<part of="element"><attributes xmlns:acme="urn:example:acme" acme:on="{at}"/></part>"#)).collect();
    let entries: String = keys(drawing)
        .iter()
        .map(|key| {
            if *key == task_key { format!(r#"<entry xmlns="urn:app.diacraft:extension" key="{key}">{many}</entry>"#) } else { entry_of(drawing, key) }
        })
        .collect();
    super::settings_round::hold(&mut s, &entries);
    let dir = Dir::new();
    let (_, answer) = save(&mut s, &dir, "many.bpmn");
    assert_eq!(left(&answer), None, "{answer}");
    assert_eq!(noted(&answer, "written", "bpmn_write_settings_left_out").map(|(count, _)| count), Some(1), "{answer}");
}

/// A detail may be a secret: no answer says what it holds, whether it is written, or left out.
#[test]
fn v19_no_answer_holds_the_value_of_a_detail() {
    let dir = Dir::new();
    let file = V1
        .replace("http://example.com/ship", &format!("http://{SECRET}.invalid/ship"))
        .replace("2027-03-01T08:00:00Z", SECRET)
        .replace("total &gt; 100", SECRET);
    let (mut s, told) = open(&dir, &file);
    assert!(!told.to_string().contains(SECRET), "{told}");
    let (saved, answer) = save(&mut s, &dir, "kept.bpmn");
    assert_eq!(saved.matches(SECRET).count(), 3, "{saved}");
    assert!(!answer.to_string().contains(SECRET), "{answer}");
    let task = shape_of(doc(&s), 1, "T");
    let wait = shape_of(doc(&s), 1, "W");
    run(&mut s, "shapedata.set", json!({"id": task, "row": "BpmnTaskType", "value": "User"}));
    run(&mut s, "shapedata.set", json!({"id": wait, "row": "BpmnTriggerOrResult", "value": "Message"}));
    let (saved, answer) = save(&mut s, &dir, "changed.bpmn");
    assert_eq!(saved.matches(SECRET).count(), 1, "{saved}");
    let (count, mut names) = left(&answer).unwrap();
    names.sort();
    assert_eq!((count, names), (2, vec!["Ship".to_owned(), "Wait".to_owned()]));
    assert!(!answer.to_string().contains(SECRET), "{answer}");
}

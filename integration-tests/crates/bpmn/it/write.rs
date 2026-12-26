//! The writer of BPMN files: the text of a file, and its ids.

mod closed;
mod details;
mod everything;
mod kinds;
mod limits;
mod make;
mod most;
mod order;
mod settings;
mod shared;
mod texts;
mod there_and_back;

use diacraft_bpmn::write::{Ids, Refusal, Written, model, write};
use diacraft_container::xml::{El, parse};

use make::{drawn, edge, file, flow, key, nodes, one_process, page, process, shape, task, text};
use model::{File, Key, Plane, Position, Scope, Trigger};

/// The first vector as the specification writes it.
const FIRST: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" xmlns:color="http://www.omg.org/spec/BPMN/non-normative/color/1.0" xmlns:diacraft="urn:app.diacraft:extension" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns="urn:app.diacraft:bpmn" id="definitions" targetNamespace="urn:app.diacraft:bpmn" exporter="DiaCraft" exporterVersion="0.3.1">
  <bpmn:process id="process_1" name="Page-1" isExecutable="false">
    <bpmn:startEvent id="event_1_1">
      <bpmn:outgoing>flow_1_40</bpmn:outgoing>
    </bpmn:startEvent>
    <bpmn:task id="activity_1_20" name="Pay">
      <bpmn:incoming>flow_1_40</bpmn:incoming>
    </bpmn:task>
    <bpmn:sequenceFlow id="flow_1_40" sourceRef="event_1_1" targetRef="activity_1_20"/>
  </bpmn:process>
  <bpmndi:BPMNDiagram id="diagram_1" name="Page-1" resolution="96">
    <bpmndi:BPMNPlane id="diagram_1_plane" bpmnElement="process_1" diacraft:pageX="0" diacraft:pageY="0" diacraft:pageWidth="816" diacraft:pageHeight="1056">
      <bpmndi:BPMNShape id="event_1_1_di" bpmnElement="event_1_1">
        <dc:Bounds x="81" y="81" width="30" height="30"/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="activity_1_20_di" bpmnElement="activity_1_20">
        <dc:Bounds x="240" y="60" width="96" height="72"/>
        <bpmndi:BPMNLabel/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNEdge id="flow_1_40_di" bpmnElement="flow_1_40">
        <di:waypoint x="111" y="96"/>
        <di:waypoint x="240" y="96"/>
      </bpmndi:BPMNEdge>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>
"##;

fn first() -> File {
    let content = Scope { nodes: vec![start(1), task(20, "Pay")], flows: vec![flow(40, 1, 20)], ..Scope::default() };
    let mut file = one_process(content);
    let mut pay = shape(key(20), (240.0, 60.0, 96.0, 72.0));
    pay.label = Some(None);
    file.pages[0].diagram.shapes = vec![shape(key(1), (81.0, 81.0, 30.0, 30.0)), pay];
    file.pages[0].diagram.edges = vec![edge(key(40), &[(111.0, 96.0), (240.0, 96.0)])];
    file
}

fn start(shape: u32) -> model::Node {
    make::node(shape, "", make::event(Position::Start, &[Trigger::None]))
}

fn try_written(file: &File) -> Result<Written, Refusal> {
    write(file, &Ids::of(file), None)
}

/// The text of `file`.
fn written(file: &File) -> String {
    String::from_utf8(try_written(file).unwrap().bytes).unwrap()
}

/// The root of `file` as it is written.
fn root(file: &File) -> El {
    parse(written(file).as_bytes()).unwrap()
}

/// Every element in `el` that is called `name`, itself among them, in the order of the text.
fn all<'e>(el: &'e El, name: &str) -> Vec<&'e El> {
    let mut found: Vec<&El> = if el.name == name { vec![el] } else { Vec::new() };
    found.extend(el.elements().flat_map(|child| all(child, name)));
    found
}

/// The element of `el` whose id is `id`.
fn by_id<'e>(el: &'e El, id: &str) -> &'e El {
    fn find<'e>(el: &'e El, id: &str) -> Option<&'e El> {
        if el.attr("id") == Some(id) { Some(el) } else { el.elements().find_map(|child| find(child, id)) }
    }
    find(el, id).unwrap_or_else(|| panic!("nothing has the id {id}"))
}

/// The texts of the children of `el` that are called `name`.
fn texts_of(el: &El, name: &str) -> Vec<String> {
    el.elements().filter(|child| child.name == name).map(El::text).collect()
}

#[test]
fn an_event_and_a_task_are_written_to_the_byte() {
    let written = try_written(&first()).unwrap();
    assert_eq!(String::from_utf8(written.bytes).unwrap(), FIRST);
    assert_eq!(written.dropped, 0);
}

#[test]
fn of_two_shapes_with_one_id_the_older_keeps_it_wherever_it_stands() {
    // The copy was sent to the back, and the third task has an id that is no XML name.
    let mut file = drawn(one_process(Scope { nodes: vec![task(21, "Pay"), start(1), task(20, "Pay"), task(22, "Pay")], ..Scope::default() }));
    file.kept = vec![(key(22), text("9 x")), (key(21), text("T1")), (key(20), text("T1"))];
    let ids = Ids::of(&file);
    assert_eq!([20, 21, 22, 1].map(|shape| ids.id(key(shape)).unwrap()), ["T1", "activity_1_21", "activity_1_22", "event_1_1"]);
    assert_eq!(ids.replaced(), [key(21), key(22)]);
    let root = root(&file);
    assert_eq!(by_id(&root, "T1_di").attr("bpmnElement"), Some("T1"));

    // An id that is kept is taken before any is made.
    file.pages[0].processes[0].content.nodes.push(task(23, "Pay"));
    file.kept.push((key(23), text("event_1_1")));
    let ids = Ids::of(&file);
    assert_eq!([23, 1].map(|shape| ids.id(key(shape)).unwrap()), ["event_1_1", "event_1_1_1"]);
    assert_eq!(ids.replaced(), [key(21), key(22)]);
}

#[test]
fn a_new_page_gets_another_id_than_the_one_an_opened_process_has() {
    let one = |number: u32, shape: u32| {
        let mut step = task(1, "Pay");
        step.common.key = Key::Shape { page: number, shape };
        page(number, Plane::Process, None, vec![process(Key::PageProcess(number), "", Scope { nodes: vec![step], ..Scope::default() })])
    };
    let mut file = drawn(file(vec![one(1, 1), one(2, 1)]));
    file.kept = vec![(Key::PageProcess(1), text("process_2"))];
    let ids = Ids::of(&file);
    assert_eq!((ids.id(Key::PageProcess(1)), ids.id(Key::PageProcess(2))), (Some("process_2"), Some("process_2_1")));
    let planes: Vec<String> = all(&root(&file), "bpmndi:BPMNPlane").iter().map(|plane| plane.attr("bpmnElement").unwrap().to_owned()).collect();
    assert_eq!(planes, ["process_2", "process_2_1"]);
}

#[test]
fn ids_that_differ_by_the_case_of_a_letter_are_two() {
    let mut file = nodes(vec![task(1, ""), task(2, "")]);
    file.kept = vec![(key(1), text("t1")), (key(2), text("T1"))];
    let ids = Ids::of(&file);
    assert_eq!((ids.id(key(1)), ids.id(key(2)), ids.replaced().len()), (Some("t1"), Some("T1"), 0));
    assert!(ids.is_taken("t1") && ids.is_taken("t1_di") && !ids.is_taken("T1_DI"));
}

#[test]
fn what_is_not_in_the_file_has_no_id_and_takes_none() {
    let mut file = nodes(vec![task(2, "")]);
    file.kept = vec![(key(1), text("T1")), (key(2), text("T1"))];
    let ids = Ids::of(&file);
    assert_eq!((ids.id(key(1)), ids.id(key(2)), ids.replaced().len()), (None, Some("T1"), 0));
}

#[test]
fn one_file_gives_the_same_bytes_whatever_the_order_of_its_kept_ids() {
    let mut file = everything::everything();
    // Alike, no names, and two for one shape.
    let ids = [(20, "T1"), (21, "T1"), (22, "a:b"), (10, "x y"), (41, "T1_di"), (11, "event_1_10"), (70, "D"), (70, "C")];
    file.kept = ids.map(|(shape, id)| (key(shape), text(id))).to_vec();
    file.kept.push((Key::Definitions, text("T1")));
    let whole = written(&file);
    assert_eq!(whole, written(&file));
    for _ in 0..file.kept.len() {
        file.kept.rotate_left(1);
        assert!(whole == written(&file), "another order gives other bytes");
    }
    file.kept.reverse();
    assert!(whole == written(&file), "the reverse order gives other bytes");
    assert_eq!(Ids::of(&file).replaced(), [key(10), key(20), key(21), key(22)]);
}

//! A sub-process is drawn open when its shape says so, or when the diagram that its shape stands on draws the shape of an element that it holds. A line does not count, nor
//! does an event attached to the sub-process itself.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{Node, Page};

use crate::support::ROOM;

const DEFS: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" targetNamespace="urn:t">"#;

/// The shapes a diagram says nothing of.
const UNSAID: &str = "";
const CLOSED: &str = r#"isExpanded="false""#;

fn read(body: &str) -> Drawing {
    let text = format!("{DEFS}{body}</definitions>");
    diacraft_bpmn::read(text.as_bytes(), ROOM).unwrap_or_else(|error| panic!("{error}\n{text}"))
}

fn shape(of: &str, x: u32, more: &str) -> String {
    format!(r#"<bpmndi:BPMNShape bpmnElement="{of}" {more}><dc:Bounds x="{x}" y="10" width="100" height="80"/></bpmndi:BPMNShape>"#)
}

fn diagram(of: &str, body: &str) -> String {
    format!(r#"<bpmndi:BPMNDiagram><bpmndi:BPMNPlane bpmnElement="{of}">{body}</bpmndi:BPMNPlane></bpmndi:BPMNDiagram>"#)
}

fn node<'a>(page: &'a Page, id: &str) -> &'a Node {
    page.nodes.iter().find(|node| &*node.label.id == id).unwrap_or_else(|| panic!("no node {id} on {page:?}"))
}

/// The id of the node that holds the node `id` on the page, empty for none.
fn holder<'a>(page: &'a Page, id: &str) -> &'a str {
    node(page, id).inside.and_then(|at| page.nodes.get(at)).map_or("", |held_by| &held_by.label.id)
}

/// The place of the node `id` in the order of the page, which is the order it is drawn in.
fn place(page: &Page, id: &str) -> usize {
    page.nodes.iter().position(|node| &*node.label.id == id).unwrap_or_else(|| panic!("no node {id}"))
}

/// The process `p`: the element `element` called `U` with the attributes `attributes`, holding a start, a task, an end, a data object and a note.
fn holding(element: &str, attributes: &str) -> String {
    let body = r#"<startEvent id="S2"/><sequenceFlow id="G1" sourceRef="S2" targetRef="I"/><userTask id="I"/><sequenceFlow id="G2" sourceRef="I" targetRef="E2"/><endEvent id="E2"/>
        <dataObjectReference id="D2"/><textAnnotation id="N2"><text>Both</text></textAnnotation>"#;
    format!(r#"<process id="p"><{element} id="U" {attributes}>{body}</{element}></process>"#)
}

/// The sub-process first in the plane after its steps, so that only what it holds puts it behind them.
fn drawn(said: &str) -> String {
    let steps = [shape("S2", 20, UNSAID), shape("I", 140, UNSAID), shape("E2", 260, UNSAID), shape("D2", 380, UNSAID), shape("N2", 500, UNSAID)];
    format!("{}{}", steps.concat(), shape("U", 0, said))
}

#[test]
fn every_kind_of_sub_process_is_open_by_what_its_diagram_draws() {
    let kinds = [("subProcess", ""), ("subProcess", r#"triggeredByEvent="true""#), ("adHocSubProcess", ""), ("transaction", "")];
    for (element, attributes) in kinds {
        for said in [UNSAID, CLOSED] {
            let drawing = read(&format!("{}{}", holding(element, attributes), diagram("p", &drawn(said))));
            let page = &drawing.pages[0];
            let what = format!("{element} {attributes} {said}");
            assert!(node(page, "U").is_expanded, "{what}");
            assert_eq!(["S2", "I", "E2", "D2", "N2"].map(|id| holder(page, id)), ["U"; 5], "{what}");
            assert!(["S2", "I", "E2", "D2", "N2"].iter().all(|id| place(page, "U") < place(page, id)), "{what}: {page:?}");
        }
    }
}

/// A sub-process that draws one element is as open as one that draws them all: any element counts.
#[test]
fn a_single_note_of_a_sub_process_is_enough() {
    let drawing = read(&format!("{}{}", holding("subProcess", ""), diagram("p", &[shape("U", 0, CLOSED), shape("N2", 20, UNSAID)].concat())));
    assert!(node(&drawing.pages[0], "U").is_expanded);
}

#[test]
fn a_sub_process_whose_steps_are_on_another_diagram_or_on_none_stays_closed() {
    let elsewhere = diagram("U", &[shape("S2", 20, UNSAID), shape("I", 140, UNSAID)].concat());
    for more in [String::new(), elsewhere] {
        let drawing = read(&format!("{}{}{more}", holding("subProcess", ""), diagram("p", &shape("U", 0, CLOSED))));
        assert!(!node(&drawing.pages[0], "U").is_expanded, "{}", drawing.pages.len());
        if let Some(own) = drawing.pages.get(1) {
            assert_eq!([holder(own, "S2"), holder(own, "I")], ["", ""]);
        }
    }
}

/// A call holds nothing in its model, so nothing drawn beside it opens it.
#[test]
fn a_call_activity_is_open_only_when_its_shape_says_so() {
    let body = r#"<process id="p"><callActivity id="c"/><task id="t"/></process>"#;
    let drawing = read(&format!("{body}{}", diagram("p", &[shape("c", 0, UNSAID), shape("t", 20, UNSAID)].concat())));
    assert!(!node(&drawing.pages[0], "c").is_expanded);
}

/// The outer one does not say, the inner one says closed, and the inner one's steps are on a diagram of its own.
#[test]
fn a_sub_process_in_a_sub_process_opens_by_what_each_holds() {
    let body = r#"<process id="p"><subProcess id="O"><startEvent id="os"/><subProcess id="N"><task id="deep"/></subProcess></subProcess></process>"#;
    let main = diagram("p", &[shape("O", 0, UNSAID), shape("os", 20, UNSAID), shape("N", 140, CLOSED)].concat());
    let own = diagram("N", &shape("deep", 0, UNSAID));
    let drawing = read(&format!("{body}{main}{own}"));
    let page = &drawing.pages[0];
    assert!(node(page, "O").is_expanded);
    assert!(!node(page, "N").is_expanded);
    assert_eq!([holder(page, "os"), holder(page, "N"), holder(page, "O")], ["O", "O", ""]);
    assert_eq!(holder(&drawing.pages[1], "deep"), "");
}

/// A sub-process that draws only what a sub-process inside it holds, which no shape shows, holds that too.
#[test]
fn what_is_held_at_any_depth_opens_it() {
    let body = r#"<process id="p"><subProcess id="O"><subProcess id="N"><task id="deep"/></subProcess></subProcess></process>"#;
    let drawing = read(&format!("{body}{}", diagram("p", &[shape("O", 0, UNSAID), shape("deep", 20, UNSAID)].concat())));
    let page = &drawing.pages[0];
    assert!(node(page, "O").is_expanded);
    assert_eq!(holder(page, "deep"), "O");
}

/// Some files put the event of a sub-process's own edge into it, and a sub-process keeps the line of its own data association in its element. Neither is content that opens it.
#[test]
fn a_line_and_an_event_on_its_own_edge_do_not_open_a_sub_process() {
    let body = r#"<process id="p"><subProcess id="U"><boundaryEvent id="b" attachedToRef="U"><timerEventDefinition/></boundaryEvent><property id="x"/>
        <dataInputAssociation id="in"><sourceRef>R</sourceRef><targetRef>x</targetRef></dataInputAssociation></subProcess><dataObjectReference id="R"/></process>"#;
    let line = r#"<bpmndi:BPMNEdge bpmnElement="in"><di:waypoint x="240" y="50"/><di:waypoint x="100" y="50"/></bpmndi:BPMNEdge>"#;
    let shapes = [shape("U", 0, UNSAID), shape("R", 240, UNSAID), shape("b", 30, UNSAID)].concat();
    let drawing = read(&format!("{body}{}", diagram("p", &format!("{shapes}{line}"))));
    assert!(!node(&drawing.pages[0], "U").is_expanded);
}

/// The line of a flow of its own, with no shape of a step, opens nothing either.
#[test]
fn the_line_of_a_flow_that_a_sub_process_holds_does_not_open_it() {
    let edge = r#"<bpmndi:BPMNEdge bpmnElement="G1"><di:waypoint x="120" y="50"/><di:waypoint x="240" y="50"/></bpmndi:BPMNEdge>"#;
    let drawing = read(&format!("{}{}", holding("subProcess", ""), diagram("p", &format!("{}{edge}", shape("U", 0, UNSAID)))));
    assert!(!node(&drawing.pages[0], "U").is_expanded);
}

/// An event on the edge of a step inside it is one of its steps.
#[test]
fn an_event_on_a_step_inside_a_sub_process_opens_it() {
    let body = r#"<process id="p"><subProcess id="U"><task id="t"/><boundaryEvent id="b" attachedToRef="t"><timerEventDefinition/></boundaryEvent></subProcess></process>"#;
    let drawing = read(&format!("{body}{}", diagram("p", &[shape("U", 0, UNSAID), shape("b", 30, UNSAID)].concat())));
    assert!(node(&drawing.pages[0], "U").is_expanded);
}

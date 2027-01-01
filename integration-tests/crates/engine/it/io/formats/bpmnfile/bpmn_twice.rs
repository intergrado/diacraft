//! What opening a BPMN model costs, and that opening leaves its pages worked out whole: a page is worked out once while it opens, and the looks and roles that wait for it work out only what they changed.

use std::fmt::Write as _;

use diacraft_engine::Session;
use serde_json::json;

use crate::{run, support::native_common::Dir};

/// The root of a process model whose diagram is drawn where the file says, with a color namespace when one is named.
fn painted_page(tasks: usize, colored: bool) -> String {
    const TOTAL: &str = r#"<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" targetNamespace="urn:t">"#;
    let columns = 10;
    let mut text = String::from(TOTAL);
    text.push_str(r#"<bpmn:process id="p">"#);
    for at in 0..tasks {
        write!(text, r#"<bpmn:task id="t{at}" name="Task {at}"/>"#).unwrap();
    }
    for row in 0..tasks / columns {
        for column in 0..columns - 1 {
            let from = row * columns + column;
            write!(text, r#"<bpmn:sequenceFlow id="f{from}" sourceRef="t{from}" targetRef="t{}"/>"#, from + 1).unwrap();
        }
    }
    text.push_str("</bpmn:process>");
    if colored {
        text.push_str(r#"<bpmndi:BPMNDiagram xmlns:color="http://www.omg.org/spec/BPMN/non-normative/color/1.0">"#);
    } else {
        text.push_str("<bpmndi:BPMNDiagram>");
    }
    text.push_str(r#"<bpmndi:BPMNPlane bpmnElement="p">"#);
    for at in 0..tasks {
        let (x, y) = ((at % columns) * 180, (at / columns) * 150);
        let paint = if colored && at == 0 { r##"color:background-color="#ffcc00""## } else { "" };
        write!(text, r#"<bpmndi:BPMNShape bpmnElement="t{at}" {paint}><dc:Bounds x="{x}" y="{y}" width="100" height="80"/></bpmndi:BPMNShape>"#)
            .unwrap();
    }
    for row in 0..tasks / columns {
        for column in 0..columns - 1 {
            let from = row * columns + column;
            let (x, y) = (column * 180 + 100, row * 150 + 40);
            let to = x + 80;
            write!(text, r#"<bpmndi:BPMNEdge bpmnElement="f{from}"><di:waypoint x="{x}" y="{y}"/><di:waypoint x="{to}" y="{y}"/></bpmndi:BPMNEdge>"#)
                .unwrap();
        }
    }
    text.push_str("</bpmndi:BPMNPlane></bpmndi:BPMNDiagram></bpmn:definitions>");
    text
}

/// The evaluator's steps for opening `text` as a BPMN file.
fn opening(text: &str) -> u64 {
    let dir = Dir::new();
    let path = dir.write("page.bpmn", text.as_bytes());
    let mut s = Session::isolated();
    diacraft_calc::work::reset();
    let answer = run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(answer["file"]["variant"], "bpmn");
    diacraft_calc::work::steps()
}

#[test]
fn a_colored_task_does_not_work_the_whole_page_out_again() {
    let plain = opening(&painted_page(110, false));
    let colored = opening(&painted_page(110, true));
    assert!(colored < plain * 3 / 2, "a colored task works the page out again: {colored} steps beside {plain}");
}

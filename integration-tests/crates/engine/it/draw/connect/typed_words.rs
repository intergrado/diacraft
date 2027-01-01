//! Words typed on a connector that had none stand upright, whichever file the connector came from, at once and after a shape at its end moved. A turn that the connector or its master
//! holds is kept, also one of 0.

use std::f64::consts::{PI, TAU};

use diacraft_doc::{Cell, CellAddr, RowKey, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::text_block_place;
use serde_json::json;

use crate::io::line_words::{LINE, WAYS, at_of, joined, said, shape_of};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// Drawings whose connectors have no label, two or more in most.
const FILES: [(&str, &str); 6] = [
    ("flow.mmd", "flowchart TD\n  A[One] --> B[Two]\n  A --> C[Three]\n"),
    ("class.mmd", "classDiagram\n  Animal <|-- Duck\n  Animal <|-- Fish\n"),
    ("a.dot", "digraph { a -> b; a -> c; }\n"),
    (
        "a.graphml",
        r#"<?xml version="1.0"?><graphml xmlns="http://graphml.graphdrawing.org/xmlns"><graph edgedefault="directed"><node id="a"/><node id="b"/><node id="c"/><edge source="a" target="b"/><edge source="a" target="c"/></graph></graphml>"#,
    ),
    (
        "a.drawio",
        r#"<mxfile><diagram id="p" name="Page-1"><mxGraphModel page="1" pageWidth="850" pageHeight="1100"><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="a" value="A" vertex="1" parent="1"><mxGeometry x="400" y="400" width="100" height="60" as="geometry"/></mxCell><mxCell id="b" value="B" vertex="1" parent="1"><mxGeometry x="80" y="80" width="100" height="60" as="geometry"/></mxCell><mxCell id="e" style="edgeStyle=orthogonalEdgeStyle;" edge="1" parent="1" source="a" target="b"><mxGeometry relative="1" as="geometry"/></mxCell><mxCell id="f" edge="1" parent="1" source="b" target="a"><mxGeometry relative="1" as="geometry"/></mxCell></root></mxGraphModel></diagram></mxfile>"#,
    ),
    (
        "a.bpmn",
        r#"<?xml version="1.0"?><definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" id="d" targetNamespace="t"><process id="p"><task id="a" name="A"/><task id="b" name="B"/><sequenceFlow id="f" sourceRef="a" targetRef="b"/></process><bpmndi:BPMNDiagram id="x"><bpmndi:BPMNPlane id="y" bpmnElement="p"><bpmndi:BPMNShape id="sa" bpmnElement="a"><dc:Bounds x="100" y="100" width="100" height="80"/></bpmndi:BPMNShape><bpmndi:BPMNShape id="sb" bpmnElement="b"><dc:Bounds x="400" y="300" width="100" height="80"/></bpmndi:BPMNShape><bpmndi:BPMNEdge id="ef" bpmnElement="f"><di:waypoint x="200" y="140"/><di:waypoint x="300" y="140"/><di:waypoint x="300" y="340"/><di:waypoint x="400" y="340"/></bpmndi:BPMNEdge></bpmndi:BPMNPlane></bpmndi:BPMNDiagram></definitions>"#,
    ),
];

/// How far the words of the connector `id` are from upright, in radians.
fn off_upright(s: &Session, id: u32) -> f64 {
    let way = text_block_place(s.document().unwrap(), 1, id).unwrap().direction;
    ((way + PI).rem_euclid(TAU) - PI).abs()
}

fn connectors(s: &Session) -> Vec<u32> {
    let doc = s.document().unwrap();
    doc.page(1).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| !said(doc, *id, "BeginX").is_empty()).collect()
}

#[test]
fn words_typed_on_a_connector_of_a_file_that_had_none_stand_upright() {
    let mut lying = Vec::new();
    for (name, text) in FILES {
        let dir = Dir::new();
        let path = dir.write(name, text.as_bytes());
        let ids = connectors(&opened(&path));
        assert!(!ids.is_empty(), "{name}");
        for id in ids {
            for moves in [false, true] {
                let mut s = opened(&path);
                if moves {
                    run(&mut s, "shape.move", json!({ "ids": [1], "dx": 0.4, "dy": 0.3 }));
                }
                run(&mut s, "shape.set_text", json!({ "id": id, "text": "typed" }));
                let off = off_upright(&s, id);
                if off > 1e-6 {
                    lying.push(format!("{name}, connector {id}, {}: {:.1} degrees", if moves { "moved first" } else { "at once" }, off.to_degrees()));
                }
            }
        }
    }
    assert!(lying.is_empty(), "{lying:#?}");
}

/// The session of [`joined`] with its connector as an older drawing may hold it: no turn in any sheet, and the record of one that a person gave.
fn with_no_turn_and_a_record() -> Session {
    let mut s = joined(WAYS[5].1, "Yes");
    let mut doc = s.document().unwrap().clone();
    let sheet = SheetRef::Shape(at_of(&doc, 1, LINE));
    let mut counted = doc.counted_mut(&sheet).unwrap();
    counted.remove_cell(&CellAddr::direct("TxtAngle"));
    counted.set_cell(&record(), Cell::constant(Value::from_text("1"))).unwrap();
    s.edit("build", |held| {
        *held = doc;
        Ok(())
    })
    .unwrap();
    s
}

fn record() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name("DiaCraftTextLocalAngle"), "Value")
}

#[test]
fn a_label_that_no_sheet_turns_stands_upright_after_a_route_whatever_is_recorded_of_it() {
    let mut s = with_no_turn_and_a_record();
    assert!(off_upright(&s, LINE) > 0.5, "the case needs a label along its line");
    run(&mut s, "shape.move", json!({ "ids": [2], "dx": 0.5, "dy": 0.5 }));
    assert!(off_upright(&s, LINE) < 1e-6, "{} radians", off_upright(&s, LINE));
    let held = shape_of(s.document().unwrap(), 1, LINE).sheet.lookup(&record());
    assert!(!matches!(held, diacraft_doc::Lookup::Found(_)), "the record of a turn that nobody gave is gone");
}

#[test]
fn a_turn_of_0_that_a_person_gave_keeps_the_label_along_its_line() {
    let mut s = joined(WAYS[5].1, "Yes");
    run(&mut s, "text.block_rotate", json!({ "id": LINE, "angle": 0 }));
    for _ in 0..2 {
        run(&mut s, "shape.move", json!({ "ids": [2], "dx": 0.5, "dy": 0.5 }));
        assert!(off_upright(&s, LINE) > 0.5, "{} radians", off_upright(&s, LINE));
    }
}

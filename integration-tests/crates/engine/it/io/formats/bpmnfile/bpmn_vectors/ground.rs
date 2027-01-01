//! The ground of the words of a BPMN flow without a label: it is in the drawing to cover the line when words are typed on it.

use super::*;

/// A process with a sequence flow `f` and an association `as`, a task `a`, a start event `s` and a note `n`, with the words and the label bounds when given, and a waypoint path when asked.
fn process_file(flow_name: Option<&str>, assoc_name: Option<&str>, bounds: Option<[f64; 4]>, path: bool) -> String {
    let name = flow_name.map_or_else(String::new, |name| format!(r#" name="{name}""#));
    let points = if path { &[(50.0, 60.0), (110.0, 60.0)][..] } else { &[][..] };
    let line = edge("f", points);
    let line = if let Some([x, y, width, height]) = bounds {
        line.replace(
            "</bpmndi:BPMNEdge>",
            &format!(
                r#"<bpmndi:BPMNLabel labelStyle="st"><dc:Bounds x="{x}" y="{y}" width="{width}" height="{height}"/></bpmndi:BPMNLabel></bpmndi:BPMNEdge>"#
            ),
        )
    } else {
        line
    };
    let assoc_points = if path { &[(300.0, 135.0), (210.0, 60.0)][..] } else { &[][..] };
    let more = assoc_name.map_or_else(String::new, |name| format!(r#"diacraft:name="{name}""#));
    let line_assoc = edge_with("as", assoc_points, &more);
    let model = format!(
        r#"<bpmn:process id="p"><bpmn:startEvent id="s"/><bpmn:task id="a"/><bpmn:sequenceFlow id="f" sourceRef="s" targetRef="a"{name}/>
        <bpmn:textAnnotation id="n"><bpmn:text>Note</bpmn:text></bpmn:textAnnotation><bpmn:association id="as" sourceRef="n" targetRef="a"/></bpmn:process>"#
    );
    let shapes = [shape("s", [20.0, 45.0, 30.0, 30.0]), shape("a", [110.0, 20.0, 100.0, 80.0]), shape("n", [300.0, 120.0, 100.0, 30.0])].concat();
    let style = r#"<bpmndi:BPMNLabelStyle id="st"><dc:Font name="Arial" size="12.0"/></bpmndi:BPMNLabelStyle>"#;
    let plane = diagram(&format!("{shapes}{line}{line_assoc}")).replace("</bpmndi:BPMNDiagram>", &format!("{style}</bpmndi:BPMNDiagram>"));
    defs(&format!("{model}{plane}"))
}

/// Two pools with a task in each and a message flow `m` between them, with the words when given, and a waypoint path when asked.
fn message_file(name: Option<&str>, path: bool) -> String {
    let name = name.map_or_else(String::new, |name| format!(r#" name="{name}""#));
    let model = format!(
        r#"<bpmn:collaboration id="col"><bpmn:participant id="P" name="Shop" processRef="p"/><bpmn:participant id="Q" name="Bank" processRef="q"/>
        <bpmn:messageFlow id="m" sourceRef="a" targetRef="b"{name}/></bpmn:collaboration>
        <bpmn:process id="p"><bpmn:task id="a"/></bpmn:process><bpmn:process id="q"><bpmn:task id="b"/></bpmn:process>"#
    );
    let shapes = [
        shape("P", [50.0, 50.0, 600.0, 200.0]),
        shape("Q", [50.0, 320.0, 600.0, 200.0]),
        shape("a", [150.0, 100.0, 100.0, 80.0]),
        shape("b", [150.0, 350.0, 100.0, 80.0]),
    ]
    .concat();
    let points = if path { &[(200.0, 180.0), (200.0, 350.0)][..] } else { &[][..] };
    let line = edge("m", points);
    defs(&format!("{model}{}", diagram_of("col", "", &format!("{shapes}{line}"))))
}

fn ground(o: &Opened, of: &str) -> String {
    let id = o.of(of);
    o.cell(id, &CellAddr::direct("TextBkgnd"))
}

#[test]
fn words_typed_on_a_flow_without_a_label_stand_on_its_ground() {
    for path in [true, false] {
        for (flow_name, assoc_name, bounds) in [(None, None, None), (Some("Yes"), Some("see"), Some([70.0, 15.0, 30.0, 12.0]))] {
            let mut o = open(&process_file(flow_name, assoc_name, bounds, path));
            for of in ["f", "as"] {
                assert_eq!(ground(&o, of), "#FFFFFF", "{of} path {path} before typing");
                let id = o.of(of);
                run(&mut o.s, "shape.set_text", json!({"page": 1, "id": id, "text": "words"}));
                assert_eq!(ground(&o, of), "#FFFFFF", "{of} path {path} after typing");
            }
        }
        for name in [None, Some("Yes")] {
            let mut o = open(&message_file(name, path));
            assert_eq!(ground(&o, "m"), "#FFFFFF", "{name:?} path {path} before typing");
            let id = o.of("m");
            run(&mut o.s, "shape.set_text", json!({"page": 1, "id": id, "text": "words"}));
            assert_eq!(ground(&o, "m"), "#FFFFFF", "{name:?} path {path} after typing");
        }
    }
}

#[test]
fn a_bpmn_file_with_a_flow_without_a_label_keeps_its_bytes() {
    let dir = Dir::new();
    let first = dir.write("first.bpmn", process_file(None, None, None, true).as_bytes());
    let mut session = Session::isolated();
    run(&mut session, "file.open", json!({"path": first}));
    let saved = dir.path("saved.bpmn");
    run(&mut session, "file.save_as", json!({"path": saved, "force": true}));
    let bytes = std::fs::read(&saved).unwrap();
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": saved}));
    let second = dir.path("second.bpmn");
    run(&mut again, "file.save_as", json!({"path": second, "force": true}));
    assert_eq!(std::fs::read(&second).unwrap(), bytes, "a save with no change keeps its bytes");
}

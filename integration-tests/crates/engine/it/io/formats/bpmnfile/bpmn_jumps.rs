//! A page of a BPMN model or an XPDL package takes no line jumps: the paths are the file's, and a flow that is routed again gets no jump that its drawing never drew.

use diacraft_doc::{CellAddr, Lookup, RowKey};
use diacraft_engine::Session;
use serde_json::json;

use crate::support::jump_rows::{connectors_and_jumps, jump_code};
use crate::{run, support::native_common::Dir};

/// Two flows that cross: from A to B along the page, and from C to D down it. A fifth task stands alone.
const CROSS: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:di="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:w="http://www.omg.org/spec/DD/20100524/DI" id="d" targetNamespace="urn:t"><process id="p">
<task id="a" name="A"/><task id="b" name="B"/><task id="c" name="C"/><task id="d1" name="D"/><task id="z" name="Alone"/><sequenceFlow id="e" sourceRef="a" targetRef="b"/><sequenceFlow id="f" sourceRef="c" targetRef="d1"/></process>
<di:BPMNDiagram id="dg"><di:BPMNPlane id="pl" bpmnElement="p">
<di:BPMNShape id="sa" bpmnElement="a"><dc:Bounds x="40" y="160" width="100" height="60"/></di:BPMNShape>
<di:BPMNShape id="sb" bpmnElement="b"><dc:Bounds x="440" y="160" width="100" height="60"/></di:BPMNShape>
<di:BPMNShape id="sc" bpmnElement="c"><dc:Bounds x="240" y="20" width="100" height="60"/></di:BPMNShape>
<di:BPMNShape id="sd" bpmnElement="d1"><dc:Bounds x="240" y="300" width="100" height="60"/></di:BPMNShape>
<di:BPMNShape id="sz" bpmnElement="z"><dc:Bounds x="40" y="320" width="100" height="60"/></di:BPMNShape>
<di:BPMNEdge id="ee" bpmnElement="e"><w:waypoint x="140" y="190"/><w:waypoint x="440" y="190"/></di:BPMNEdge>
<di:BPMNEdge id="ef" bpmnElement="f"><w:waypoint x="290" y="80"/><w:waypoint x="290" y="300"/></di:BPMNEdge>
</di:BPMNPlane></di:BPMNDiagram></definitions>"#;

/// An XPDL package of a start event and an end event, joined, with no places.
const PACKAGE: &str = r#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2" Id="k" Name="K"><PackageHeader><XPDLVersion>2.2</XPDLVersion></PackageHeader><WorkflowProcesses><WorkflowProcess Id="p" Name="P"><Activities><Activity Id="s"><Event><StartEvent Trigger="None"/></Event></Activity><Activity Id="e"><Event><EndEvent/></Event></Activity></Activities><Transitions><Transition Id="f" From="s" To="e"/></Transitions></WorkflowProcess></WorkflowProcesses></Package>"#;

/// Writes `text` as `name` in `dir` and opens it in a new session.
fn opened(dir: &Dir, name: &str, text: &str) -> Session {
    let path = dir.path(name);
    std::fs::write(&path, text).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The `ID` of the shape of the element that the model calls `id`.
fn shape_of(s: &Session, id: &str) -> u32 {
    let page = s.document().unwrap().page(1).unwrap();
    let address = CellAddr::in_row("Property", None, RowKey::name("BpmnId"), "Value");
    let held = page
        .shapes
        .iter()
        .find(|shape| matches!(shape.sheet.lookup(&address), Lookup::Found(cell) if cell.value.as_ref().is_some_and(|value| value.text() == id)));
    held.expect("a shape of the element").id
}

#[test]
fn a_bpmn_flow_routed_again_takes_no_jump() {
    let dir = Dir::new();
    let mut s = opened(&dir, "cross.bpmn", CROSS);
    assert_eq!(jump_code(&mut s), 0);
    assert_eq!(connectors_and_jumps(s.document().unwrap()), (2, 0), "as the file has them");
    let a = shape_of(&s, "a");
    run(&mut s, "shape.move", json!({ "page": 1, "ids": [a], "dx": 0.0, "dy": 0.05 }));
    assert_eq!(connectors_and_jumps(s.document().unwrap()), (2, 0), "a flow routed again");
}

#[test]
fn an_xpdl_package_takes_no_jumps() {
    let dir = Dir::new();
    let mut s = opened(&dir, "k.xpdl", PACKAGE);
    assert_eq!(jump_code(&mut s), 0);
}

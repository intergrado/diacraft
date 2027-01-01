//! Opening a BPMN or XPDL file leaves each of its pages worked out whole: working the page out whole once more changes no value, no formula and no place of any cell.

use diacraft_calc::{Budget, EvalOptions, Scope, commit_in};
use diacraft_engine::Session;
use serde_json::json;

use crate::{run, support::native_common::Dir};

/// The root of a BPMN file.
const DEFS: &str = r#"<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" xmlns:diacraft="urn:app.diacraft:extension" targetNamespace="urn:t">"#;

/// The namespace of a shape's colors.
const COLOR: &str = r#"xmlns:color="http://www.omg.org/spec/BPMN/non-normative/color/1.0""#;

/// A label style of 24 units, which makes the names larger than their masters'.
const FONT: &str = r#"<bpmndi:BPMNLabelStyle id="L"><dc:Font name="Arial" size="24"/></bpmndi:BPMNLabelStyle>"#;

fn defs(body: &str) -> String {
    format!("{DEFS}{body}</bpmn:definitions>")
}

fn with_diagram(body: &str, diagram: &str) -> String {
    defs(&format!(r#"<bpmn:process id="p">{body}</bpmn:process>{diagram}"#))
}

/// The diagram of `of` with `more` attributes and `body` on its plane, and the label style when a label names one.
fn drawn(of: &str, more: &str, body: &str) -> String {
    let font = if body.contains("labelStyle") { FONT } else { "" };
    format!(r#"<bpmndi:BPMNDiagram {more}><bpmndi:BPMNPlane bpmnElement="{of}">{body}</bpmndi:BPMNPlane>{font}</bpmndi:BPMNDiagram>"#)
}

fn shape(of: &str, bounds: [f64; 4], more: &str) -> String {
    let [x, y, w, h] = bounds;
    format!(r#"<bpmndi:BPMNShape bpmnElement="{of}" {more}><dc:Bounds x="{x}" y="{y}" width="{w}" height="{h}"/></bpmndi:BPMNShape>"#)
}

fn label_at(x: f64, y: f64, w: f64, h: f64, style: bool) -> String {
    let style = if style { r#"labelStyle="L""# } else { "" };
    format!(r#"<bpmndi:BPMNLabel {style}><dc:Bounds x="{x}" y="{y}" width="{w}" height="{h}"/></bpmndi:BPMNLabel>"#)
}

fn named(of: &str, bounds: [f64; 4], more: &str, label: &str) -> String {
    let [x, y, w, h] = bounds;
    format!(r#"<bpmndi:BPMNShape bpmnElement="{of}" {more}><dc:Bounds x="{x}" y="{y}" width="{w}" height="{h}"/>{label}</bpmndi:BPMNShape>"#)
}

fn edge(of: &str, points: &[(f64, f64)], more: &str, label: &str) -> String {
    let points: String = points.iter().map(|(x, y)| format!(r#"<di:waypoint x="{x}" y="{y}"/>"#)).collect();
    format!(r#"<bpmndi:BPMNEdge bpmnElement="{of}" {more}>{points}{label}</bpmndi:BPMNEdge>"#)
}

/// Writes `text` as `file` and opens it, then works each page out whole once more and asserts that nothing changed.
fn settled_opening(name: &str, file: &str, text: &str) {
    let dir = Dir::new();
    let path = dir.write(file, text.as_bytes());
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(answer["file"]["kind"], "drawing", "{name}: {answer}");
    let doc = s.document().unwrap();
    let mut again = doc.clone();
    for page in &doc.pages {
        let report = commit_in(&mut again, &Budget::default(), EvalOptions::default(), Scope::Page(page.id));
        assert!(!report.budget_exhausted && !report.memory_exhausted, "{name}: page {} could not be worked out whole: {report:?}", page.id);
    }
    assert_eq!(again, *doc, "{name}: working the pages out whole again changed the drawing");
}

/// The reader's simple model, its colors and label places, names whose boxes follow their letters, and the roles of an activity.
fn simple_files() -> Vec<(&'static str, &'static str, String)> {
    let mut files = Vec::new();
    let simple = r#"<bpmn:process id="p"><bpmn:startEvent id="s" name="Order in"/><bpmn:task id="t" name="Check"/><bpmn:endEvent id="e"/><bpmn:sequenceFlow id="f1" sourceRef="s" targetRef="t"/><bpmn:sequenceFlow id="f2" sourceRef="t" targetRef="e"/></bpmn:process>"#;
    files.push(("a model with no diagram", "m.bpmn", defs(simple)));
    let colored_body = r#"<bpmn:startEvent id="s" name="Go"/><bpmn:userTask id="t" name="Check"/><bpmn:exclusiveGateway id="g" name="Which"/>
        <bpmn:dataObjectReference id="d" name="Form"/><bpmn:sequenceFlow id="f" name="Then" sourceRef="g" targetRef="t"/>"#;
    let colors = format!(
        "{}{}{}{}{}",
        named(
            "s",
            [100.0, 0.0, 30.0, 30.0],
            r##"color:background-color="#ffcc00" color:border-color="#003366""##,
            &label_at(80.0, 40.0, 80.0, 20.0, true)
        ),
        named(
            "t",
            [200.0, 0.0, 100.0, 80.0],
            r##"color:background-color="#ffcc00" color:border-color="#003366""##,
            &label_at(210.0, 20.0, 80.0, 20.0, true)
        ),
        shape("g", [400.0, 0.0, 40.0, 40.0], r##"color:background-color="#00ff00" color:border-color="#003366""##),
        shape("d", [500.0, 0.0, 36.0, 50.0], r##"color:background-color="#ffcc00" color:border-color="#003366""##),
        edge(
            "f",
            &[(420.0, 20.0), (450.0, 20.0), (450.0, 40.0), (500.0, 40.0)],
            r##"color:border-color="#003366""##,
            &label_at(430.0, 30.0, 40.0, 20.0, true)
        ),
    );
    files.push(("colors and label places", "colors.bpmn", with_diagram(colored_body, &drawn("p", COLOR, &colors))));
    let sized_body = r#"<bpmn:startEvent id="s" name="The order has arrived"/><bpmn:exclusiveGateway id="g" name="Which way?"/>
        <bpmn:dataObjectReference id="d" name="Form"/><bpmn:dataStoreReference id="k" name="Payroll system"/>
        <bpmn:task id="t" name="Check the order"/><bpmn:sequenceFlow id="f" name="The goods are on their way" sourceRef="g" targetRef="t"/>"#;
    let names = format!(
        "{}{}{}{}{}{}",
        named("s", [100.0, 100.0, 36.0, 36.0], "", r#"<bpmndi:BPMNLabel labelStyle="L"/>"#),
        named("g", [300.0, 100.0, 50.0, 50.0], "", r#"<bpmndi:BPMNLabel labelStyle="L"/>"#),
        named("d", [500.0, 100.0, 36.0, 50.0], "", r#"<bpmndi:BPMNLabel labelStyle="L"/>"#),
        named("k", [700.0, 100.0, 50.0, 50.0], "", r#"<bpmndi:BPMNLabel labelStyle="L"/>"#),
        named("t", [900.0, 100.0, 100.0, 80.0], "", r#"<bpmndi:BPMNLabel labelStyle="L"/>"#),
        edge("f", &[(350.0, 125.0), (900.0, 125.0)], "", r#"<bpmndi:BPMNLabel labelStyle="L"/>"#),
    );
    files.push(("names whose boxes follow their letters", "sized.bpmn", with_diagram(sized_body, &drawn("p", "", &names))));
    let resources = r#"<bpmn:resource id="resource_1" name="Clerk"/><bpmn:resource id="resource_3" name="Printer" diacraft:kind="Entity"/>"#;
    let task = r#"<bpmn:process id="p"><bpmn:task id="t" name="Check">
        <bpmn:performer name="Responsible"><bpmn:resourceRef>resource_1</bpmn:resourceRef></bpmn:performer>
        <bpmn:resourceRole name="Informed"><bpmn:resourceRef>resource_3</bpmn:resourceRef></bpmn:resourceRole>
        </bpmn:task></bpmn:process>"#;
    files.push(("roles of an activity", "roles.bpmn", defs(&format!("{resources}{task}"))));
    files
}

/// Boundary events of a task, a collapsed sub-process and an expanded sub-process.
fn boundary_file() -> (&'static str, &'static str, String) {
    let body = r#"<bpmn:task id="t" name="Work"/><bpmn:subProcess id="c" name="Collapsed"/><bpmn:subProcess id="x" name="Expanded"><bpmn:task id="inner" name="Inner"/></bpmn:subProcess>
        <bpmn:boundaryEvent id="low" attachedToRef="t"><bpmn:timerEventDefinition/></bpmn:boundaryEvent>
        <bpmn:boundaryEvent id="high" attachedToRef="t" cancelActivity="false"><bpmn:messageEventDefinition/></bpmn:boundaryEvent>
        <bpmn:boundaryEvent id="side" attachedToRef="c"><bpmn:errorEventDefinition/></bpmn:boundaryEvent>
        <bpmn:boundaryEvent id="wide" attachedToRef="x"><bpmn:escalationEventDefinition/></bpmn:boundaryEvent>"#;
    let shapes = [
        named("t", [100.0, 100.0, 100.0, 80.0], r##"color:background-color="#ffcc00""##, &label_at(110.0, 120.0, 80.0, 20.0, true)),
        named("low", [132.0, 162.0, 36.0, 36.0], r##"color:border-color="#003366""##, ""),
        shape("high", [110.0, 82.0, 36.0, 36.0], ""),
        shape("c", [300.0, 100.0, 100.0, 80.0], r#"isExpanded="false""#),
        shape("side", [382.0, 122.0, 36.0, 36.0], ""),
        shape("x", [500.0, 100.0, 300.0, 200.0], r#"isExpanded="true""#),
        shape("inner", [560.0, 160.0, 100.0, 80.0], ""),
        shape("wide", [600.0, 282.0, 36.0, 36.0], ""),
    ]
    .concat();
    ("boundary events", "boundary.bpmn", with_diagram(body, &drawn("p", COLOR, &shapes)))
}

/// A pool with two lanes, one of them colored, and colored tasks and flow.
fn pool_file() -> (&'static str, &'static str, String) {
    let body = r#"<bpmn:collaboration id="c"><bpmn:participant id="pw" name="Shop" processRef="p"/></bpmn:collaboration>
        <bpmn:process id="p"><bpmn:laneSet><bpmn:lane id="one" name="One"><bpmn:flowNodeRef>a</bpmn:flowNodeRef></bpmn:lane>
        <bpmn:lane id="two" name="Two"><bpmn:flowNodeRef>b</bpmn:flowNodeRef></bpmn:lane></bpmn:laneSet>
        <bpmn:task id="a" name="First"/><bpmn:task id="b" name="Second"/>
        <bpmn:sequenceFlow id="f" name="Then" sourceRef="a" targetRef="b"/></bpmn:process>"#;
    let shapes = format!(
        "{}{}{}{}{}{}",
        named(
            "pw",
            [20.0, 20.0, 760.0, 400.0],
            r##"color:background-color="#ffcc00" color:border-color="#003366""##,
            r#"<bpmndi:BPMNLabel labelStyle="L"/>"#
        ),
        shape("one", [50.0, 20.0, 730.0, 200.0], r##"color:background-color="#00ff00""##),
        named("two", [50.0, 220.0, 730.0, 200.0], "", r#"<bpmndi:BPMNLabel labelStyle="L"/>"#),
        named("a", [100.0, 80.0, 100.0, 80.0], r##"color:background-color="#ffcc00""##, r#"<bpmndi:BPMNLabel labelStyle="L"/>"#),
        shape("b", [400.0, 80.0, 100.0, 80.0], r##"color:border-color="#003366""##),
        edge("f", &[(200.0, 120.0), (400.0, 120.0)], r##"color:border-color="#003366""##, r#"<bpmndi:BPMNLabel labelStyle="L"/>"#),
    );
    ("a pool with colored lanes", "pool.bpmn", defs(&format!("{body}{}", drawn("c", COLOR, &shapes))))
}

/// An expanded sub-process with colored tasks and a boundary event of its own.
fn expanded_file() -> (&'static str, &'static str, String) {
    let body = r#"<bpmn:process id="p"><bpmn:subProcess id="S" name="Handle"><bpmn:task id="A" name="Look"/><bpmn:task id="B" name="Sign"/>
        <bpmn:sequenceFlow id="f" sourceRef="A" targetRef="B"/></bpmn:subProcess><bpmn:task id="C" name="Pay"/>
        <bpmn:sequenceFlow id="g" sourceRef="S" targetRef="C"/>
        <bpmn:boundaryEvent id="w" attachedToRef="S"><bpmn:escalationEventDefinition/></bpmn:boundaryEvent></bpmn:process>"#;
    let shapes = format!(
        "{}{}{}{}{}{}",
        shape("S", [100.0, 100.0, 500.0, 300.0], r#"isExpanded="true""#),
        named(
            "A",
            [140.0, 200.0, 100.0, 80.0],
            r##"color:background-color="#ffcc00" color:border-color="#003366""##,
            r#"<bpmndi:BPMNLabel labelStyle="L"/>"#
        ),
        named("B", [300.0, 200.0, 100.0, 80.0], r##"color:background-color="#ffcc00""##, r#"<bpmndi:BPMNLabel labelStyle="L"/>"#),
        shape("C", [700.0, 200.0, 100.0, 80.0], ""),
        shape("w", [132.0, 382.0, 36.0, 36.0], ""),
        edge("f", &[(240.0, 240.0), (300.0, 240.0)], r##"color:border-color="#003366""##, ""),
    );
    ("an expanded sub-process with colored tasks", "expanded.bpmn", defs(&format!("{body}{}", drawn("p", COLOR, &shapes))))
}

/// A text annotation whose larger words make its group's box grow and its leader member follow.
fn annotation_file() -> (&'static str, &'static str, String) {
    let body = r#"<bpmn:textAnnotation id="n"><bpmn:text>A note whose words grow</bpmn:text></bpmn:textAnnotation>"#;
    let shapes = named(
        "n",
        [100.0, 100.0, 120.0, 60.0],
        r##"color:background-color="#ffcc00" color:border-color="#003366""##,
        r#"<bpmndi:BPMNLabel labelStyle="L"/>"#,
    );
    ("a member that reads its group", "annotation.bpmn", with_diagram(body, &drawn("p", COLOR, &shapes)))
}

/// A model whose second diagram is a page of an expanded sub-process inside it.
fn two_page_file() -> (&'static str, &'static str, String) {
    let body = r#"<bpmn:process id="p"><bpmn:startEvent id="s" name="Start"/><bpmn:subProcess id="sp" name="Deep"><bpmn:task id="x" name="Inside"/></bpmn:subProcess>
        <bpmn:endEvent id="e" name="End"/><bpmn:sequenceFlow id="f1" sourceRef="s" targetRef="sp"/><bpmn:sequenceFlow id="f2" sourceRef="sp" targetRef="e"/></bpmn:process>"#;
    let main = format!(
        "{}{}{}{}{}",
        shape("s", [0.0, 30.0, 36.0, 36.0], ""),
        shape("sp", [100.0, 8.0, 100.0, 80.0], r#"isExpanded="false""#),
        shape("e", [260.0, 30.0, 36.0, 36.0], ""),
        edge("f1", &[(36.0, 48.0), (100.0, 48.0)], "", ""),
        edge("f2", &[(200.0, 48.0), (260.0, 48.0)], "", ""),
    );
    let second = drawn(
        "sp",
        &format!(r#"name="Deep" {COLOR}"#),
        &named("x", [0.0, 0.0, 100.0, 80.0], r##"color:background-color="#ffcc00""##, r#"<bpmndi:BPMNLabel labelStyle="L"/>"#),
    );
    ("two pages of one model", "two.bpmn", defs(&format!("{body}{}{second}", drawn("p", r#"name="Main""#, &main))))
}

/// The XPDL package of the reader's vectors.
fn xpdl_file() -> (&'static str, &'static str, String) {
    let xpdl = r#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2" Id="k" Name="K"><PackageHeader><XPDLVersion>2.2</XPDLVersion></PackageHeader><WorkflowProcesses><WorkflowProcess Id="p" Name="P"><Activities><Activity Id="s" Name="Order in"><Event><StartEvent Trigger="None"/></Event></Activity><Activity Id="t" Name="Check"><Implementation><Task/></Implementation></Activity><Activity Id="e"><Event><EndEvent/></Event></Activity></Activities><Transitions><Transition Id="f1" From="s" To="t"/><Transition Id="f2" From="t" To="e"/></Transitions></WorkflowProcess></WorkflowProcesses></Package>"#;
    ("an XPDL package", "package.xpdl", xpdl.to_owned())
}

/// Every file of the reader's vectors and the hard cases of finishing a page.
fn files() -> Vec<(&'static str, &'static str, String)> {
    let mut files = simple_files();
    files.extend([boundary_file(), pool_file(), expanded_file(), annotation_file(), two_page_file(), xpdl_file()]);
    files
}

#[test]
fn every_file_opens_with_its_pages_worked_out_whole() {
    for (name, file, text) in files() {
        settled_opening(name, file, &text);
    }
}

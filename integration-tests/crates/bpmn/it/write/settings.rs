//! The settings of other programs in a file that is written: each vector's settings by hand, and the whole file they give.

mod again;
mod condition;
mod hostile;
mod limits;
mod places;
mod prefixes;
mod vectors;

use std::sync::Arc;

use diacraft_bpmn::model::{Part, same};
use diacraft_bpmn::write::Kept;
use diacraft_container::xml::{El, Node as Child, parse};

use super::make::{self, edge, flow, key, nodes, one_process, shape, task, text};
use super::model::{File, Key, Node, NodeKind, Of, Position, Repeats, Scope, Settings, Task, Trigger, Work};
use super::{all, by_id, root, try_written};

const ACME: (&str, &str) = ("xmlns:acme", "urn:example:acme");
const BETA: (&str, &str) = ("xmlns:beta", "urn:example:beta");

/// The namespaces that every file declares, with the default one that the vectors keep.
const SPACES: &str = r#"xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" xmlns:color="http://www.omg.org/spec/BPMN/non-normative/color/1.0" xmlns:diacraft="urn:app.diacraft:extension" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance""#;

/// The settings of a task that pays, an engine's: what stands in its extension, each alone as the drawing holds it.
const PAY: [&str; 3] = [
    r#"<acme:inputs xmlns:acme="urn:example:acme">
            <acme:input name="token">s3cret</acme:input>
            <!-- set by the team -->
            <acme:input name="rule"><![CDATA[a < b && c]]></acme:input>
          </acme:inputs>"#,
    r#"<beta:note xmlns:beta="urn:example:beta" xml:space="preserve">  two  </beta:note>"#,
    r#"<acme:retry xmlns:acme="urn:example:acme" times="3"/>"#,
];

/// The first vector as it is saved, `SPACES` left out.
const FIRST: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions SPACES xmlns="http://example.com/pay" xmlns:acme="urn:example:acme" xmlns:beta="urn:example:beta" id="Defs" targetNamespace="http://example.com/pay" exporter="DiaCraft" exporterVersion="0.3.1" acme:platform="Engine 8">
  <bpmn:process id="Proc" name="Page-1" isExecutable="false" acme:history="30">
    <bpmn:extensionElements>
      <acme:start by="web"/>
    </bpmn:extensionElements>
    <bpmn:startEvent id="S">
      <bpmn:outgoing>F</bpmn:outgoing>
    </bpmn:startEvent>
    <bpmn:serviceTask id="T" name="Pay" acme:topic="pay">
      <bpmn:extensionElements>
        <acme:inputs>
            <acme:input name="token">s3cret</acme:input>
            <!-- set by the team -->
            <acme:input name="rule">a &lt; b &amp;&amp; c</acme:input>
          </acme:inputs>
        <beta:note xml:space="preserve">  two  </beta:note>
        <acme:retry times="3"/>
      </bpmn:extensionElements>
      <bpmn:incoming>F</bpmn:incoming>
      <bpmn:multiInstanceLoopCharacteristics acme:collection="orders"/>
    </bpmn:serviceTask>
    <bpmn:sequenceFlow id="F" sourceRef="S" targetRef="T">
      <bpmn:extensionElements>
        <acme:listener event="take"/>
      </bpmn:extensionElements>
    </bpmn:sequenceFlow>
  </bpmn:process>
  <bpmndi:BPMNDiagram id="Dia" name="Page-1" resolution="96">
    <bpmndi:BPMNPlane id="Dia_plane" bpmnElement="Proc" diacraft:pageX="0" diacraft:pageY="0" diacraft:pageWidth="816" diacraft:pageHeight="1056">
      <bpmndi:BPMNShape id="S_di" bpmnElement="S">
        <dc:Bounds x="100" y="100" width="36" height="36"/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="T_di" bpmnElement="T" beta:tint="#abc">
        <dc:Bounds x="200" y="78" width="100" height="80"/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNEdge id="F_di" bpmnElement="F">
        <di:extension>
          <beta:route kind="hand"/>
        </di:extension>
        <di:waypoint x="136" y="118"/>
        <di:waypoint x="200" y="118"/>
      </bpmndi:BPMNEdge>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>
"##;

/// What stands on `of`, as a drawing holds it: attributes with the declarations they need before them, and elements and comments that stand alone.
fn part(of: Of, attributes: &[(&str, &str)], content: &[&str]) -> Part {
    let child = |text: &&str| match text.strip_prefix("<!--").and_then(|text| text.strip_suffix("-->")) {
        Some(comment) => Child::Comment(comment.to_owned()),
        None => Child::El(parse(text.as_bytes()).unwrap()),
    };
    let attributes = attributes.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect();
    Part { attributes, content: content.iter().map(child).collect(), ..Part::new(of) }
}

fn held(parts: Vec<Part>) -> Arc<Settings> {
    Arc::new(Settings { parts, ..Settings::default() })
}

/// A plain task with the settings `parts`.
fn holding(shape: u32, parts: Vec<Part>) -> Node {
    let mut step = task(shape, "");
    step.common.settings = held(parts);
    step
}

/// The text of `file` and what is told of its settings. The words of what is told name no value of one, and the reader opens the file.
fn kept(file: &File) -> (String, Kept) {
    let written = try_written(file).unwrap();
    let told = format!("{:?}", written.settings);
    assert!(!told.contains("s3cret"), "{told}");
    diacraft_bpmn::read(&written.bytes, 1 << 30).unwrap();
    (String::from_utf8(written.bytes).unwrap(), written.settings)
}

/// `file` without its settings.
fn plain(file: &File) -> File {
    let mut file = file.clone();
    set_all(&mut file, &Arc::default());
    file
}

/// Gives everything in `file` that can hold settings `settings`.
fn set_all(file: &mut File, settings: &Arc<Settings>) {
    file.settings = Arc::clone(settings);
    for resource in &mut file.resources {
        resource.settings = Arc::clone(settings);
    }
    for message in &mut file.messages {
        message.settings = Arc::clone(settings);
    }
    for page in &mut file.pages {
        page.settings = Arc::clone(settings);
        if let Some(collaboration) = &mut page.collaboration {
            collaboration.common.settings = Arc::clone(settings);
            collaboration.participants.iter_mut().for_each(|participant| participant.common.settings = Arc::clone(settings));
            collaboration.flows.iter_mut().for_each(|flow| flow.common.settings = Arc::clone(settings));
            set_artifacts(&mut collaboration.artifacts, settings);
        }
        for process in &mut page.processes {
            process.common.settings = Arc::clone(settings);
            set_scope(&mut process.content, settings);
        }
    }
}

fn set_scope(scope: &mut Scope, settings: &Arc<Settings>) {
    for set in &mut scope.lanes {
        set.settings = Arc::clone(settings);
        set.lanes.iter_mut().for_each(|lane| lane.common.settings = Arc::clone(settings));
    }
    for node in &mut scope.nodes {
        node.common.settings = Arc::clone(settings);
        node.inputs.iter_mut().chain(&mut node.outputs).for_each(|flow| flow.common.settings = Arc::clone(settings));
        if let NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } = &mut node.kind {
            set_scope(content, settings);
        }
    }
    scope.data.iter_mut().for_each(|data| data.common.settings = Arc::clone(settings));
    scope.flows.iter_mut().for_each(|flow| flow.common.settings = Arc::clone(settings));
    set_artifacts(&mut scope.artifacts, settings);
}

fn set_artifacts(artifacts: &mut [super::model::Artifact], settings: &Arc<Settings>) {
    use super::model::Artifact::{Annotation, Association, Group};
    for artifact in artifacts {
        let (Annotation { common, .. } | Group { common, .. } | Association { common, .. }) = artifact;
        common.settings = Arc::clone(settings);
    }
}

/// The first vector: a start event and a service task of an engine, with a flow between them.
fn first() -> File {
    let start = make::node(1, "", make::event(Position::Start, &[Trigger::None]));
    let mut pay = pay(2);
    pay.common.name = text("Pay");
    let mut take = flow(3, 1, 2);
    take.common.settings = held(vec![
        part(Of::Element, &[], &[r#"<acme:listener xmlns:acme="urn:example:acme" event="take"/>"#]),
        part(Of::Shape, &[], &[r#"<beta:route xmlns:beta="urn:example:beta" kind="hand"/>"#]),
    ]);
    let mut file = one_process(Scope { nodes: vec![start, pay], flows: vec![take], ..Scope::default() });
    file.namespace = Some(text("http://example.com/pay"));
    file.settings = held(vec![part(Of::Element, &[ACME, ("acme:platform", "Engine 8")], &[])]);
    let page = &mut file.pages[0];
    page.settings = held(vec![part(Of::Process, &[ACME, ("acme:history", "30")], &[r#"<acme:start xmlns:acme="urn:example:acme" by="web"/>"#])]);
    page.diagram.shapes = vec![shape(key(1), (100.0, 100.0, 36.0, 36.0)), shape(key(2), (200.0, 78.0, 100.0, 80.0))];
    page.diagram.edges = vec![edge(key(3), &[(136.0, 118.0), (200.0, 118.0)])];
    let ids = [(Key::Definitions, "Defs"), (Key::PageProcess(1), "Proc"), (Key::Diagram(1), "Dia"), (key(1), "S"), (key(2), "T"), (key(3), "F")];
    file.kept = ids.map(|(key, id)| (key, text(id))).to_vec();
    file
}

/// The service task of the first vector, which repeats.
fn pay(shape: u32) -> Node {
    let work = Work::Task { task: Task::Service, script: text("") };
    let mut pay = make::node(shape, "", NodeKind::Activity { work, repeats: Repeats::Parallel, is_compensation: false });
    pay.common.settings = held(vec![
        part(Of::Element, &[ACME, ("acme:topic", "pay")], &PAY),
        part(Of::Loop, &[ACME, ("acme:collection", "orders")], &[]),
        part(Of::Shape, &[BETA, ("beta:tint", "#abc")], &[]),
    ]);
    pay
}

/// The namespaces that `kept` names, in its order.
fn namespaces(kept: &Kept) -> Vec<&str> {
    kept.namespaces.iter().map(AsRef::as_ref).collect()
}

/// Whether nothing of the settings is told but the namespaces.
fn is_all_there(kept: &Kept) -> bool {
    kept.left_out.is_empty() && kept.given_up.is_empty()
}

#[test]
fn an_engine_s_settings_stand_in_the_file_to_the_byte() {
    let (file, told) = kept(&first());
    assert_eq!(file, FIRST.replace("SPACES", SPACES));
    assert_eq!(namespaces(&told), ["urn:example:acme", "urn:example:beta"]);
    assert!(is_all_there(&told));
}

#[test]
fn a_file_without_settings_has_nothing_told_of_them() {
    let (file, told) = kept(&plain(&first()));
    assert_eq!(told, Kept::default());
    assert!(!file.contains("acme") && !file.contains("beta") && !file.contains("extensionElements") && !file.contains("di:extension"));
}

#[test]
fn a_refusal_says_no_word_of_a_setting() {
    // A flow to nowhere, and a name that is longer than a file has room for.
    let mut nowhere = first();
    nowhere.pages[0].processes[0].content.flows[0].target = key(99);
    let mut long = first();
    long.pages[0].processes[0].content.nodes[1].common.name = text(&"&".repeat(100_000));
    for file in [nowhere, long] {
        let refusal = try_written(&file).unwrap_err();
        let words = format!("{refusal} {refusal:?}");
        assert!(["s3cret", "acme", "beta", "token"].iter().all(|word| !words.contains(word)), "{words}");
        assert_eq!(refusal, try_written(&plain(&file)).unwrap_err());
    }
}

/// `el` without the attributes, the elements and the declarations of any prefix but those of `own`. A blank text is nothing.
fn without_foreign(el: &El, own: &[&str]) -> El {
    let is_own = |name: &str| match name.strip_prefix("xmlns:") {
        Some(prefix) => own.contains(&prefix),
        None => name.split_once(':').is_none_or(|(prefix, _)| own.contains(&prefix)),
    };
    let mut children = Vec::new();
    for child in &el.children {
        match child {
            // The writer's own elements all have a prefix, which none of them declares.
            Child::El(child) if child.name.contains(':') && is_own(&child.name) && child.attr(&format!("xmlns:{}", child.prefix())).is_none() => {
                let is_extension = child.name == "bpmn:extensionElements" || child.name == "di:extension";
                let child = without_foreign(child, own);
                if !is_extension || !child.children.is_empty() {
                    children.push(Child::El(child));
                }
            }
            Child::Text(text) if !text.trim().is_empty() => children.push(Child::Text(text.clone())),
            _ => {}
        }
    }
    El { name: el.name.clone(), attrs: el.attrs.iter().filter(|(name, _)| is_own(name)).cloned().collect(), children }
}

/// Tests that the file of `file` is the one without settings, once their names are taken out of it.
fn assert_plain_beside_them(file: &File) {
    let own = ["bpmn", "bpmndi", "dc", "di", "color", "diacraft", "xsi"];
    let (with, without) = (without_foreign(&root(file), &own), without_foreign(&root(&plain(file)), &own));
    assert!(with == without, "{with:#?}\n{without:#?}");
}

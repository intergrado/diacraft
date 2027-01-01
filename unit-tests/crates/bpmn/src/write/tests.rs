#[path = "../../../../../integration-tests/crates/bpmn/it/write/make.rs"]
#[expect(dead_code, reason = "the integration tests use the rest")]
pub(super) mod make;
#[path = "../../../../../integration-tests/crates/bpmn/it/write/most.rs"]
pub(super) mod most;

use diacraft_container::xml::{Node, parse};

use super::model::{Artifact, Expression, Key, Position, Scope, Trigger};
use super::part::{Part, Place};
use super::room::Further;
use super::*;
use make::{common, event, flow, key, node, one_process, text};

/// A process of one event with a condition and a flow from it to itself, and a group.
fn small() -> model::File {
    let mut way = flow(2, 1, 1);
    way.condition = Some(Expression { text: text("x"), language: text("") });
    let group = Artifact::Group { common: common(key(3), ""), value: text("G") };
    let start = node(1, "If", event(Position::Start, &[Trigger::Conditional]));
    let mut file = one_process(Scope { nodes: vec![start], flows: vec![way], artifacts: vec![group], ..Scope::default() });
    file.pages[0].diagram.shapes[0].label = Some(None);
    file
}

fn written(room: &Room) -> String {
    let file = small();
    String::from_utf8(write_with(&file, &Ids::of(&file), None, room).unwrap().bytes).unwrap()
}

/// The text of the file with `further` for the element at `at`.
fn with(at: Place, further: Further) -> String {
    let mut room = Room::default();
    room.further.insert(at, further);
    written(&room)
}

fn el(text: &str) -> El {
    parse(text.as_bytes()).unwrap()
}

#[test]
fn a_further_namespace_is_declared_after_the_writers_own() {
    let room = Room { declarations: vec![("acme".to_owned(), "urn:acme".to_owned())], ..Room::default() };
    assert!(written(&room).contains(" xmlns=\"urn:app.diacraft:bpmn\" xmlns:acme=\"urn:acme\" id=\"definitions\""));
}

#[test]
fn a_further_attribute_stands_after_those_of_every_element() {
    let diagram = Key::Diagram(1);
    let own = |part| (key(1), part);
    for (at, tag) in [
        ((Key::Definitions, Part::Itself), "exporterVersion=\"0.3.1\""),
        ((Key::PageProcess(1), Part::Itself), "isExecutable=\"false\""),
        ((Key::Definitions, Part::Category), "<bpmn:category id=\"category\""),
        ((Key::Definitions, Part::Value(0)), "value=\"G\""),
        (own(Part::Itself), "<bpmn:startEvent id=\"event_1_1\" name=\"If\""),
        (own(Part::Definition(0)), "<bpmn:conditionalEventDefinition id=\"event_1_1_definition\""),
        (own(Part::Drawn), "bpmnElement=\"event_1_1\""),
        (own(Part::Label), "<bpmndi:BPMNLabel"),
        ((key(2), Part::Itself), "targetRef=\"event_1_1\""),
        ((key(2), Part::Condition), "<bpmn:conditionExpression xsi:type=\"bpmn:tFormalExpression\""),
        ((key(3), Part::Itself), "categoryValueRef=\"artifact_1_3_value\""),
        ((diagram, Part::Itself), "resolution=\"96\""),
        ((diagram, Part::Plane), "diacraft:pageHeight=\"1056\""),
    ] {
        let further = Further { attributes: vec![("acme:a".to_owned(), "<1>".to_owned())], ..Further::default() };
        let text = with(at, further);
        assert_eq!(text.matches("acme:a").count(), 1, "{at:?}");
        assert!(text.contains(&format!("{tag} acme:a=\"&lt;1>\"")), "{at:?}: {text}");
    }
}

#[test]
fn a_further_element_stands_in_the_extension_after_diacrafts_own() {
    let mut file = small();
    let row = model::Row { name: text("Cost"), ..model::Row::default() };
    file.pages[0].processes[0].content.nodes[0].common.rows = vec![row];
    let mut room = Room::default();
    let further = || Further { extension: vec![Node::El(el("<acme:x>1 <acme:y/></acme:x>"))], ..Further::default() };
    for at in [(key(1), Part::Itself), (key(2), Part::Itself), (key(1), Part::Drawn), (key(1), Part::Label), (Key::Diagram(1), Part::Plane)] {
        room.further.insert(at, further());
    }
    let text = String::from_utf8(write_with(&file, &Ids::of(&file), None, &room).unwrap().bytes).unwrap();
    let after_own = "        </diacraft:shapeData>\n        <acme:x>1 <acme:y/></acme:x>\n      </bpmn:extensionElements>\n";
    let alone = "      <bpmn:extensionElements>\n        <acme:x>1 <acme:y/></acme:x>\n      </bpmn:extensionElements>\n";
    let on_plane = "diacraft:pageHeight=\"1056\">\n      <di:extension>\n        <acme:x>1 <acme:y/></acme:x>\n      </di:extension>\n";
    let on_shape =
        "bpmnElement=\"event_1_1\">\n        <di:extension>\n          <acme:x>1 <acme:y/></acme:x>\n        </di:extension>\n        <dc:Bounds";
    let on_label = "<bpmndi:BPMNLabel>\n          <di:extension>\n            <acme:x>1 <acme:y/></acme:x>\n          </di:extension>\n        </bpmndi:BPMNLabel>";
    for expected in [after_own, alone, on_plane, on_shape, on_label] {
        assert!(text.contains(expected), "{expected}\nis not in\n{text}");
    }
}

#[test]
fn a_further_child_of_a_definition_stands_in_it_for_the_writers_own() {
    let at = (key(1), Part::Definition(0));
    let own = "<bpmn:condition xsi:type=\"bpmn:tFormalExpression\"/>";
    assert!(written(&Room::default()).contains(own));
    let text = with(at, Further { children: vec![el("<bpmn:condition>x > 1</bpmn:condition>")], ..Further::default() });
    assert!(text.contains(">\n        <bpmn:condition>x &gt; 1</bpmn:condition>\n      </bpmn:conditionalEventDefinition>"), "{text}");
    assert!(!text.contains(own));
}

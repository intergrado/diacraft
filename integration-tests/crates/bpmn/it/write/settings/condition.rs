//! The settings of another program inside a condition are no part of its text.

use diacraft_bpmn::model::{Condition, Expression, LinkKind};
use diacraft_bpmn::write::{Ids, write};

use super::*;

/// The condition holds only an extension element of another program, whose text is its setting.
const FILE: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:acme="urn:example:acme" id="Defs" targetNamespace="http://example.com/pay">
  <process id="P">
    <startEvent id="S"/>
    <task id="T"/>
    <sequenceFlow id="F" sourceRef="S" targetRef="T">
      <conditionExpression xsi:type="tFormalExpression"><extensionElements><acme:hint xmlns:acme="urn:example:acme">big</acme:hint></extensionElements></conditionExpression>
    </sequenceFlow>
  </process>
</definitions>"#;

fn settings() -> Settings {
    Settings { parts: vec![part(Of::Condition, &[], &[r#"<acme:hint xmlns:acme="urn:example:acme">big</acme:hint>"#])], names: Vec::new() }
}

fn file() -> File {
    let start = make::node(1, "", make::event(Position::Start, &[Trigger::None]));
    let step = task(2, "");
    let mut way = flow(3, 1, 2);
    way.condition = Some(Expression::default());
    way.common.settings = held(vec![part(Of::Condition, &[], &[r#"<acme:hint xmlns:acme="urn:example:acme">big</acme:hint>"#])]);
    one_process(Scope { nodes: vec![start, step], flows: vec![way], ..Scope::default() })
}

#[test]
fn an_extension_element_of_another_program_in_a_condition_is_no_part_of_the_condition() {
    let original = diacraft_bpmn::read(FILE.as_bytes(), 1 << 30).unwrap();
    let link = &original.pages[0].links[0];
    assert_eq!(link.condition, None);
    assert_eq!(link.settings, settings());

    let mut file = file();
    let mut written = write(&file, &Ids::of(&file), None).unwrap().bytes;
    for _ in 0..2 {
        let drawing = diacraft_bpmn::read(&written, 1 << 30).unwrap();
        let link = &drawing.pages[0].links[0];
        assert_eq!(link.kind, LinkKind::Sequence(Condition::Expression));
        assert_eq!(link.condition, None);
        assert_eq!(link.settings, settings());
        file.pages[0].processes[0].content.flows[0].condition = Some(Expression::default());
        let again = write(&file, &Ids::of(&file), None).unwrap().bytes;
        assert_eq!(again, written);
        written = again;
    }
}

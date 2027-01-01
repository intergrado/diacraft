//! What the element of a shape leaves for DiaCraft's own row to say.

use diacraft_bpmn::model::{DataRole, Form, Kind, Leaves, Position, Task, Trigger};

use super::{file, node, process, read};

fn event(position: Position, trigger: Trigger) -> Kind {
    Kind::Event { position, trigger }
}

/// An intermediate event without a trigger is written as one that throws, for BPMN has no other element for it. So one that throws and has no definition says nothing of where it stands.
#[test]
fn an_event_that_throws_without_a_definition_is_an_intermediate_one() {
    let drawing = read(&process(
        r#"<intermediateThrowEvent id="t0"/><intermediateThrowEvent id="t1"><messageEventDefinition/></intermediateThrowEvent>
        <intermediateThrowEvent id="t2"><messageEventDefinition/><signalEventDefinition/></intermediateThrowEvent>
        <intermediateThrowEvent id="t3"><eventDefinitionRef>none</eventDefinitionRef></intermediateThrowEvent>
        <intermediateCatchEvent id="c0"/><intermediateCatchEvent id="c1"><timerEventDefinition/></intermediateCatchEvent>
        <task id="a"/><boundaryEvent id="b" attachedToRef="a"><timerEventDefinition/></boundaryEvent><startEvent id="s"/><endEvent id="e"/>"#,
    ));
    for (id, position, trigger, leaves) in [
        ("t0", Position::Intermediate, Trigger::None, Leaves::Position),
        ("t1", Position::IntermediateThrowing, Trigger::Message, Leaves::Nothing),
        ("t2", Position::IntermediateThrowing, Trigger::Multiple, Leaves::Nothing),
        ("t3", Position::Intermediate, Trigger::None, Leaves::Position),
        ("c0", Position::Intermediate, Trigger::None, Leaves::Interruption),
        ("c1", Position::Intermediate, Trigger::Timer, Leaves::Interruption),
        ("b", Position::Intermediate, Trigger::Timer, Leaves::Nothing),
        ("s", Position::Start, Trigger::None, Leaves::Nothing),
        ("e", Position::End, Trigger::None, Leaves::Nothing),
    ] {
        let found = node(&drawing, id);
        assert_eq!((&found.kind, found.leaves), (&event(position, trigger), leaves), "{id}");
    }
}

#[test]
fn a_call_that_names_nothing_leaves_open_what_it_calls() {
    let drawing = read(&file(
        r#"<globalTask id="g"/><process id="p"><callActivity id="c0"/><callActivity id="c1" calledElement="g"/><callActivity id="c2" calledElement="p"/>
        <callActivity id="c3" calledElement="elsewhere"/><task id="a"/></process>"#,
    ));
    let task = || Form::CallOfTask(Task::Plain);
    let expected = [
        ("c0", task(), Leaves::Callee),
        ("c1", task(), Leaves::Nothing),
        ("c2", Form::CallOfProcess, Leaves::Nothing),
        ("c3", Form::CallOfProcess, Leaves::Nothing),
    ];
    for (id, form, leaves) in expected {
        let found = node(&drawing, id);
        assert!(matches!(&found.kind, Kind::Activity { form: held, .. } if *held == form) && found.leaves == leaves, "{id}: {found:?}");
    }
    assert_eq!(node(&drawing, "a").leaves, Leaves::Nothing);
}

/// The kind of an ad hoc sub-process says that it is ad hoc. That an event starts it is left for DiaCraft's own row.
#[test]
fn an_ad_hoc_sub_process_that_an_event_starts_leaves_its_boundary_open() {
    let drawing = read(&process(
        r#"<adHocSubProcess id="a" triggeredByEvent="true"/><adHocSubProcess id="b"/><subProcess id="c" triggeredByEvent="true"/><transaction id="d" triggeredByEvent="true"/>"#,
    ));
    let found = ["a", "b", "c", "d"].map(|id| node(&drawing, id).leaves);
    assert_eq!(found, [Leaves::Boundary, Leaves::Nothing, Leaves::Nothing, Leaves::Nothing]);
}

#[test]
fn a_reference_to_data_is_neither_an_input_nor_an_output() {
    let drawing = read(&process(r#"<dataObjectReference id="r"/>"#));
    assert!(matches!(node(&drawing, "r").kind, Kind::Data { role: DataRole::Plain, .. }));
}

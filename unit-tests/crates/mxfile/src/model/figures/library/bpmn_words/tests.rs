//! The words of draw.io's BPMN palette, both ways.

use super::{Element, Field, element_of, said, same, say_now};

fn owned(list: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    list.iter().map(|(key, value)| (*key, (*value).to_owned())).collect()
}

/// What `say_now` leaves of `written` when the shape holds `held` as its own and nothing else.
fn told(element: Element, written: &[(&'static str, &str)], kept: &str, held: &[(Field, &str)]) -> Vec<(&'static str, String)> {
    let mut written = owned(written);
    say_now(element, &mut written, kept, |field| held.iter().find(|(of, _)| *of == field).map(|(_, value)| ((*value).to_owned(), true)));
    written
}

#[test]
fn a_shape_is_what_its_name_and_its_master_say() {
    assert_eq!(element_of("mxgraph.bpmn.event", "bpmn.end-event"), Some(Element::Event));
    assert_eq!(element_of("mxgraph.bpmn.shape", "bpmn.start-event"), Some(Element::Event));
    assert_eq!(element_of("mxgraph.bpmn.task2", "bpmn.sub-process"), Some(Element::SubProcess));
    assert_eq!(element_of("mxgraph.bpmn.shape", "bpmn.gateway"), None, "the older gateway says no kind");
    assert_eq!(element_of("mxgraph.c4.person", "c4.person"), None);
    assert_eq!(element_of("ellipse", "bpmn.task"), None);
}

#[test]
fn the_words_of_a_style_say_each_field_once() {
    assert_eq!(said(Element::Event, "outline=catching;symbol=timer"), [(Field::EventType, "Intermediate"), (Field::Trigger, "Timer")]);
    assert_eq!(said(Element::Event, "outline=end;symbol=terminate2"), [(Field::EventType, "End"), (Field::Trigger, "None")]);
    assert_eq!(said(Element::Gateway, "outline=end;symbol=general"), [(Field::Gateway, "Inclusive")]);
    assert_eq!(said(Element::Gateway, "outline=none;symbol=none;gwType=parallel"), [(Field::Gateway, "Parallel")]);
    assert_eq!(said(Element::Gateway, "outline=none;symbol=none"), [(Field::Gateway, "Exclusive"), (Field::Marker, "FALSE")]);
    assert_eq!(said(Element::Gateway, "outline=catching;symbol=multiple"), [(Field::Gateway, "Exclusive"), (Field::EventBased, "TRUE")]);
    assert!(said(Element::Gateway, "outline=catching;symbol=timer").is_empty());
    assert_eq!(said(Element::Task, "isLoopSub=1"), [(Field::Collapsed, "TRUE")]);
    assert_eq!(said(Element::SubProcess, "bpmnShapeType=transaction;isLoopSub=1;taskMarker=abstract"), [(Field::Transaction, "TRUE")]);
    assert_eq!(said(Element::SubProcess, "outline=eventNonint;bpmnShapeType=subprocess"), [(Field::EventSubProcess, "TRUE")]);
    assert!(said(Element::Event, "symbol=foo").is_empty());
}

#[test]
fn a_task_of_no_type_is_the_same_as_an_abstract_one_and_no_other_word_is() {
    assert!(same(Field::TaskType, "None", "Abstract"));
    assert!(same(Field::TaskType, "user", "User"));
    assert!(!same(Field::TaskType, "None", "User"));
    assert!(!same(Field::Trigger, "None", "Abstract"));
}

#[test]
fn the_files_words_stay_while_the_shape_says_what_they_say() {
    let kept = "outline=catching;symbol=timer";
    let written = [("outline", "catching"), ("symbol", "timer")];
    assert_eq!(told(Element::Event, &written, kept, &[(Field::EventType, "Intermediate"), (Field::Trigger, "Timer")]), owned(&written));
    let other = told(Element::Event, &written, kept, &[(Field::EventType, "Intermediate"), (Field::Trigger, "Message")]);
    assert_eq!(other, owned(&[("outline", "catching"), ("symbol", "message")]));
}

#[test]
fn a_kind_chosen_writes_the_words_of_its_first_entry_and_one_with_no_word_writes_none() {
    let written = [("outline", "none"), ("symbol", "none"), ("gwType", "parallel")];
    let inclusive = told(Element::Gateway, &written, "outline=none;symbol=none;gwType=parallel", &[(Field::Gateway, "Inclusive")]);
    assert_eq!(inclusive, owned(&[("outline", "end"), ("symbol", "general")]));
    let cross = told(Element::Gateway, &[], "", &[(Field::Gateway, "Exclusive"), (Field::Marker, "TRUE")]);
    assert_eq!(cross, owned(&[("outline", "none"), ("symbol", "none"), ("gwType", "exclusive")]));
    let waits = told(Element::Gateway, &[], "", &[(Field::Gateway, "Exclusive"), (Field::EventBased, "TRUE"), (Field::Marker, "FALSE")]);
    assert_eq!(waits, owned(&[("outline", "catching"), ("symbol", "multiple")]));
    let none = told(Element::Task, &[("taskMarker", "user")], "taskMarker=user", &[(Field::TaskType, "Instantiating Receive")]);
    assert_eq!(none, owned(&[]));
    let plain = told(
        Element::SubProcess,
        &[("bpmnShapeType", "transaction"), ("isLoopSub", "1")],
        "bpmnShapeType=transaction;isLoopSub=1",
        &[(Field::Transaction, "FALSE")],
    );
    assert_eq!(plain, owned(&[("bpmnShapeType", "subprocess")]));
}

#[test]
fn a_flag_that_is_off_and_was_never_said_takes_no_word_away() {
    let written = [("bpmnShapeType", "subprocess"), ("outline", "eventInt")];
    let kept = "bpmnShapeType=subprocess;outline=eventInt";
    assert_eq!(told(Element::SubProcess, &written, kept, &[(Field::Transaction, "FALSE"), (Field::EventSubProcess, "TRUE")]), owned(&written));
}

#[test]
fn what_the_shape_takes_from_its_master_changes_no_word() {
    let mut written = owned(&[("outline", "eventNonint"), ("symbol", "error")]);
    say_now(Element::Event, &mut written, "outline=eventNonint;symbol=error", |field| match field {
        Field::EventType => Some(("Start (Non-Interrupting)".to_owned(), true)),
        Field::Trigger => Some(("None".to_owned(), false)),
        _ => None,
    });
    assert_eq!(written, owned(&[("outline", "eventNonint"), ("symbol", "error")]));
}

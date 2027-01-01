//! Copies of shapes: which element a reference of a copy means, and which ids it gets.

use super::super::model::Plane;
use super::super::{drawn, file, page, process};
use super::*;

/// The task that is made good again when `event` says so, with the id of the opened file.
const TASK: &str = "A";
const CALL: &str = r#"<details activityRef="A" waitForCompletion="false"/>"#;

/// What a step reads and writes with no line for it.
const PORTS: &str = r#"<details><bpmn:ioSpecification id="Io"><bpmn:dataInput id="In"/><bpmn:dataOutput id="Out"/><bpmn:inputSet><bpmn:dataInputRefs>In</bpmn:dataInputRefs></bpmn:inputSet><bpmn:outputSet><bpmn:dataOutputRefs>Out</bpmn:dataOutputRefs></bpmn:outputSet></bpmn:ioSpecification><bpmn:property id="Total"/><bpmn:dataInputAssociation id="A1"><bpmn:sourceRef>Total</bpmn:sourceRef><bpmn:targetRef>In</bpmn:targetRef></bpmn:dataInputAssociation></details>"#;

fn throw(shape: u32) -> Node {
    told(shape, Position::IntermediateThrowing, Trigger::Compensation, CALL, &[])
}

/// A file of the tasks and the events with these IDs, each task with the row `A` and each event with the row `C`.
fn with_copies(tasks: &[u32], events: &[u32]) -> File {
    let steps = tasks.iter().map(|shape| task(*shape, "")).chain(events.iter().map(|shape| throw(*shape)));
    let mut file = nodes(steps.collect());
    file.kept = tasks.iter().map(|shape| (key(*shape), text(TASK))).chain(events.iter().map(|shape| (key(*shape), text("C")))).collect();
    file
}

/// What each compensation of `file` names, in the order of the file, and who is told.
fn named(file: &File) -> (Vec<Option<String>>, Vec<Key>) {
    let (_, told) = kept(file);
    let root = root(file);
    let definitions = all(&root, "bpmn:compensateEventDefinition");
    assert!(definitions.iter().all(|definition| definition.attr("waitForCompletion") == Some("false")));
    (definitions.iter().map(|definition| definition.attr("activityRef").map(str::to_owned)).collect(), told.left_out)
}

fn ids(of: &[Option<&str>]) -> Vec<Option<String>> {
    of.iter().map(|id| id.map(str::to_owned)).collect()
}

#[test]
fn a_copy_of_the_event_alone_names_the_same_activity() {
    assert_eq!(named(&with_copies(&[1], &[2, 3])), (ids(&[Some("A"), Some("A")]), Vec::new()));
}

#[test]
fn a_copy_of_both_names_the_copy() {
    let (found, told) = named(&with_copies(&[1, 3], &[2, 4]));
    assert_eq!((found, told), (ids(&[Some("A"), Some("activity_1_3")]), Vec::new()));
}

#[test]
fn each_page_of_a_copied_page_names_its_own_activity() {
    let on = |number: u32| {
        let own = |shape: u32| Key::Shape { page: number, shape };
        let mut steps = vec![task(1, ""), throw(2)];
        steps.iter_mut().zip(1..).for_each(|(step, shape)| step.common.key = own(shape));
        page(number, Plane::Process, None, vec![process(Key::PageProcess(number), "", Scope { nodes: steps, ..Scope::default() })])
    };
    let mut whole = drawn(file(vec![on(1), on(2)]));
    whole.kept = [1, 2].into_iter().flat_map(|page| [(1, "A"), (2, "C")].map(|(shape, id)| (Key::Shape { page, shape }, text(id)))).collect();
    assert_eq!(named(&whole), (ids(&[Some("A"), Some("activity_2_1")]), Vec::new()));
    // An event whose page has no such activity reaches none on the other.
    whole.pages[1].processes[0].content.nodes.remove(0);
    whole.pages[1].diagram.shapes.remove(0);
    assert_eq!(named(&whole), (ids(&[Some("A"), None]), vec![Key::Shape { page: 2, shape: 2 }]));
}

#[test]
fn a_copy_beside_two_copies_of_the_activity_names_none() {
    let (found, told) = named(&with_copies(&[1, 3, 5], &[2, 4, 6]));
    assert_eq!((found, told), (ids(&[Some("A"), None, None]), vec![key(4), key(6)]));
}

#[test]
fn an_activity_that_is_gone_is_named_no_more() {
    assert_eq!(named(&with_copies(&[], &[2])), (ids(&[None]), vec![key(2)]));
}

#[test]
fn the_ids_in_the_details_of_a_copy_are_new_and_its_references_follow() {
    let (text, told) = kept(&nodes(vec![with(task(1, ""), Of::Element, PORTS, &[]), with(task(2, ""), Of::Element, PORTS, &[])]));
    assert_eq!(told, Details { written: 6, left_out: Vec::new() });
    let root = parse(text.as_bytes()).unwrap();
    for (step, ending) in [("activity_1_1", ""), ("activity_1_2", "_1")] {
        let step = by_id(&root, step);
        let said = |name: &str| all(step, name).iter().map(|el| el.attr("id").map_or_else(|| el.text(), str::to_owned)).collect::<Vec<_>>();
        for (name, id) in [
            ("bpmn:ioSpecification", "Io"),
            ("bpmn:dataInput", "In"),
            ("bpmn:dataInputRefs", "In"),
            ("bpmn:dataOutputRefs", "Out"),
            ("bpmn:dataInputAssociation", "A1"),
            ("bpmn:sourceRef", "Total"),
            ("bpmn:targetRef", "In"),
        ] {
            assert_eq!(said(name), [format!("{id}{ending}")], "{name}");
        }
    }
}

#[test]
fn an_association_goes_with_the_target_that_it_has_to_have() {
    let lost = |source: &str, target: &str| {
        let ports = format!(
            r#"<details><bpmn:property id="P"/><bpmn:dataOutputAssociation><bpmn:sourceRef>{source}</bpmn:sourceRef><bpmn:targetRef>{target}</bpmn:targetRef></bpmn:dataOutputAssociation></details>"#
        );
        let (text, told) = kept(&nodes(vec![with(task(1, ""), Of::Element, &ports, &[])]));
        (text.contains("dataOutputAssociation"), text.contains("sourceRef"), told.written, told.left_out)
    };
    assert_eq!(lost("P", "P"), (true, true, 2, Vec::new()));
    assert_eq!(lost("P", "s3cret"), (false, false, 1, vec![key(1)]));
    assert_eq!(lost("s3cret", "P"), (true, false, 2, vec![key(1)]));
}

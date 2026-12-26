//! What the making of a whole BPMN file costs, as counts of its work.

use std::fmt::Write as _;

use diacraft_doc::{Document, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::{Choice, Made, Pages, make};
use crate::bpmnfile::written::Class;

/// A task without a master that keeps the id `T1`.
fn copy(id: u32) -> ShapeBuilder {
    let row = |shape: ShapeBuilder, section, row, value| shape.row_cell(section, None, RowKey::name(row), "Value", value);
    let task = row(ShapeBuilder::new(id), "User", "msvShapeCategories", "Task");
    row(row(task, "Property", "BpmnElementType", "Sub-Process"), "Property", "BpmnId", "T1")
}

/// A model of `count` pools. Each has two lanes with an event on the edge of a task, a sub-process of two steps, a gateway, data and a note, and each but the first sends a message to the one
/// before it.
fn pools(count: usize) -> String {
    let (mut pools, mut messages, mut processes) = (String::new(), String::new(), String::new());
    for at in 0..count {
        write!(pools, r#"<participant id="P{at}" name="P{at}" processRef="p{at}"/>"#).unwrap();
        if at > 0 {
            write!(messages, r#"<messageFlow id="m{at}" sourceRef="a{at}" targetRef="P{}"/>"#, at - 1).unwrap();
        }
        write!(
            processes,
            r#"<process id="p{at}"><laneSet id="s{at}">
<lane id="l{at}" name="One"><flowNodeRef>b{at}</flowNodeRef><flowNodeRef>a{at}</flowNodeRef><flowNodeRef>e{at}</flowNodeRef></lane>
<lane id="k{at}" name="Two"><flowNodeRef>u{at}</flowNodeRef><flowNodeRef>g{at}</flowNodeRef><flowNodeRef>z{at}</flowNodeRef></lane></laneSet>
<startEvent id="b{at}"/>
<task id="a{at}" name="Ask"><dataOutputAssociation id="o{at}"><targetRef>d{at}</targetRef></dataOutputAssociation></task>
<boundaryEvent id="e{at}" attachedToRef="a{at}"><timerEventDefinition/></boundaryEvent>
<subProcess id="u{at}" name="Pack"><task id="v{at}"/><task id="w{at}"/><sequenceFlow id="i{at}" sourceRef="v{at}" targetRef="w{at}"/></subProcess>
<exclusiveGateway id="g{at}"/><endEvent id="z{at}"/>
<dataObjectReference id="d{at}" name="Order" dataObjectRef="c{at}"/><dataObject id="c{at}"/>
<textAnnotation id="n{at}"><text>Why</text></textAnnotation><association id="j{at}" sourceRef="n{at}" targetRef="a{at}"/>
<sequenceFlow id="f{at}" sourceRef="b{at}" targetRef="a{at}"/><sequenceFlow id="q{at}" sourceRef="a{at}" targetRef="u{at}"/>
<sequenceFlow id="r{at}" sourceRef="u{at}" targetRef="g{at}"/><sequenceFlow id="t{at}" sourceRef="g{at}" targetRef="z{at}"/>
<sequenceFlow id="x{at}" sourceRef="e{at}" targetRef="z{at}"/></process>"#
        )
        .unwrap();
    }
    format!(
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" id="d" targetNamespace="x"><collaboration id="y">{pools}{messages}</collaboration>{processes}</definitions>"#
    )
}

/// The file of all of `doc`, and what was counted while it was made.
fn work(doc: &Document) -> (Made, [(&'static str, u64); 8]) {
    use crate::tally::{draw, io};
    draw::reset();
    io::reset();
    diacraft_doc::work::reset();
    let made = make(doc, &Choice { pages: Pages::All, simulation: true, details: true }).unwrap();
    let whole = |count: usize| u64::try_from(count).unwrap();
    let counts = [
        ("shapes walked", whole(draw::nodes_walked())),
        ("rows of the glue read", whole(draw::connect_rows_read())),
        ("shapes looked for from the top of a page", whole(draw::finds())),
        ("shapes visited to find one", diacraft_doc::work::finds_visited()),
        ("elements read out of lists", diacraft_doc::work::list_reads()),
        ("sections examined", diacraft_doc::work::sections_examined()),
        ("shapes looked up by their IDs", io::process_shapes_looked_up()),
        ("kept ids looked at", io::kept_ids_looked_at()),
    ];
    (made, counts)
}

/// Every count of `large` is at most 2.2 times that of `small`.
fn assert_twice(small: &[(&'static str, u64)], large: &[(&'static str, u64)]) {
    for ((what, small), (_, large)) in small.iter().zip(large) {
        assert!(10 * large <= 22 * small, "{what}: {small} and {large}");
    }
}

/// Twice the pools with twice the elements of every kind cost at most 2.2 times the work.
#[test]
fn twice_the_elements_of_every_kind_are_twice_the_work() {
    let open = |count| crate::bpmnfile::read_unattended(pools(count).as_bytes(), "a.bpmn").unwrap().unwrap().0;
    let ((few, small), (many, large)) = (work(&open(25)), work(&open(50)));
    assert!(few.elements >= 11 * 25 && few.flows >= 7 * 25, "{} elements and {} flows", few.elements, few.flows);
    // The first pool sends no message.
    assert_eq!((many.elements, many.flows + 1), (2 * few.elements, 2 * (few.flows + 1)));
    assert!(large.iter().any(|(_, count)| *count >= 50 * 11), "{large:?}");
    assert_twice(&small, &large);
}

/// Of shapes that were copied each keeps the id of the first. All but one get another id, and the kept ones are gone through once to name them.
#[test]
fn twice_the_shapes_with_one_id_are_twice_the_work() {
    let drawing = |count: u32| DocBuilder::new().page(1, (1..=count).map(copy).fold(PageBuilder::new(), PageBuilder::shape)).build();
    let ((few, small), (many, large)) = (work(&drawing(500)), work(&drawing(1_000)));
    assert_eq!((few.told.count(Class::IdReplaced), many.told.count(Class::IdReplaced)), (499, 999));
    assert_eq!(large[7], ("kept ids looked at", 1_000));
    assert_twice(&small, &large);
}

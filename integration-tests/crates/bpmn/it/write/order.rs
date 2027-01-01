//! The order of the children of each element.

use diacraft_bpmn::model::{Direction, End, LinkKind};
use diacraft_bpmn::notes::class;
use diacraft_bpmn::write::{Ids, write};
use diacraft_container::xml::{El, parse};

use super::all;
use super::everything::{everything, last};

/// What every element of the model begins with.
const BASE: [&str; 2] = ["documentation", "extensionElements"];
/// And what every flow node has then.
const NODE: [&str; 5] = ["documentation", "extensionElements", "categoryValueRef", "incoming", "outgoing"];

/// The children of each element, as the table of the specification has them. A word in capitals stands for all elements of its kind.
const TABLE: &[(&str, &[&str], &[&str])] = &[
    (
        "bpmn:definitions",
        &[],
        &["message", "category", "dataStore", "resource", "GLOBAL TASK", "collaboration", "process", "BPMNDiagram", "relationship"],
    ),
    ("bpmn:message", &BASE, &[]),
    ("bpmn:category", &[], &["categoryValue"]),
    ("bpmn:collaboration", &BASE, &["participant", "messageFlow", "ARTIFACT"]),
    ("bpmn:participant", &BASE, &["participantMultiplicity"]),
    ("bpmn:messageFlow", &BASE, &[]),
    ("bpmn:process", &BASE, &["ioSpecification", "laneSet", "NODE", "DATA", "sequenceFlow", "ARTIFACT"]),
    ("bpmn:laneSet", &[], &["lane"]),
    ("bpmn:lane", &BASE, &["flowNodeRef"]),
    (
        "bpmn:subProcess",
        &NODE,
        &[
            "ioSpecification",
            "dataInputAssociation",
            "dataOutputAssociation",
            "performer",
            "resourceRole",
            "LOOP",
            "laneSet",
            "NODE",
            "DATA",
            "sequenceFlow",
            "ARTIFACT",
        ],
    ),
    ("bpmn:scriptTask", &NODE, &["ioSpecification", "dataInputAssociation", "dataOutputAssociation", "performer", "resourceRole", "LOOP", "script"]),
    (
        "bpmn:startEvent",
        &["documentation", "extensionElements", "categoryValueRef", "outgoing"],
        &["dataOutput", "dataOutputAssociation", "outputSet", "DEFINITION"],
    ),
    (
        "bpmn:endEvent",
        &["documentation", "extensionElements", "categoryValueRef", "incoming"],
        &["dataInput", "dataInputAssociation", "inputSet", "DEFINITION"],
    ),
    ("bpmn:conditionalEventDefinition", &[], &["condition"]),
    ("bpmn:exclusiveGateway", &NODE, &[]),
    ("bpmn:ioSpecification", &[], &["dataInput", "dataOutput", "inputSet", "outputSet"]),
    ("bpmn:inputSet", &[], &["dataInputRefs"]),
    ("bpmn:outputSet", &[], &["dataOutputRefs"]),
    ("bpmn:dataInput", &BASE, &["dataState"]),
    ("bpmn:dataOutput", &BASE, &["dataState"]),
    ("bpmn:dataInputAssociation", &[], &["sourceRef", "targetRef"]),
    ("bpmn:dataOutputAssociation", &[], &["sourceRef", "targetRef"]),
    ("bpmn:performer", &[], &["resourceRef"]),
    ("bpmn:resourceRole", &[], &["resourceRef"]),
    ("bpmn:dataObjectReference", &BASE, &["categoryValueRef", "dataState"]),
    ("bpmn:dataStoreReference", &BASE, &["categoryValueRef"]),
    ("bpmn:sequenceFlow", &BASE, &["categoryValueRef", "conditionExpression"]),
    ("bpmn:textAnnotation", &BASE, &["text"]),
    ("bpmn:group", &BASE, &[]),
    ("bpmn:association", &BASE, &[]),
    ("bpmndi:BPMNDiagram", &[], &["BPMNPlane"]),
    ("bpmndi:BPMNPlane", &[], &["BPMNShape", "BPMNEdge"]),
    ("bpmndi:BPMNShape", &[], &["Bounds", "BPMNLabel"]),
    ("bpmndi:BPMNEdge", &[], &["waypoint", "BPMNLabel"]),
    ("bpmndi:BPMNLabel", &[], &["Bounds"]),
];

/// What the name of a child is called in [`TABLE`].
fn kind(name: &str) -> &str {
    match name {
        "textAnnotation" | "group" | "association" => "ARTIFACT",
        "dataObject" | "dataObjectReference" | "dataStoreReference" => "DATA",
        "standardLoopCharacteristics" | "multiInstanceLoopCharacteristics" => "LOOP",
        name if name.starts_with("global") => "GLOBAL TASK",
        name if name.ends_with("EventDefinition") => "DEFINITION",
        name if ["Task", "Event", "Gateway", "Process"].iter().any(|end| name.ends_with(end)) => "NODE",
        "task" | "transaction" | "callActivity" => "NODE",
        name => name,
    }
}

/// The kinds of the children of `el` in their order, those of one kind side by side as one.
fn children(el: &El) -> Vec<&str> {
    let mut kinds: Vec<&str> = el.elements().map(|child| kind(child.local())).collect();
    kinds.dedup();
    kinds
}

#[test]
fn the_children_of_every_element_stand_in_the_order_of_the_schema() {
    let file = everything();
    let bytes = write(&file, &Ids::of(&file), Some(&last())).unwrap().bytes;
    // The text of the file, for whoever checks it against the schemas.
    eprintln!("{}", String::from_utf8_lossy(&bytes));
    let root = parse(&bytes).unwrap();
    for (name, first, then) in TABLE {
        let order: Vec<&str> = first.iter().chain(*then).copied().collect();
        let found: Vec<Vec<&str>> = all(&root, name).into_iter().map(children).collect();
        for kinds in &found {
            let places: Vec<Option<usize>> = kinds.iter().map(|kind| order.iter().position(|one| one == kind)).collect();
            assert!(places.iter().all(Option::is_some) && places.is_sorted(), "{name}: {kinds:?} is not in the order {order:?}");
        }
        let fullest = found.into_iter().max_by_key(Vec::len).unwrap_or_else(|| panic!("the file has no {name}"));
        assert_eq!(fullest, order, "{name} lacks a child");
    }
}

#[test]
fn a_file_with_every_element_opens_and_every_name_in_it_is_of_something_it_holds() {
    let file = everything();
    let bytes = write(&file, &Ids::of(&file), Some(&last())).unwrap().bytes;
    let drawing = diacraft_bpmn::read(&bytes, 1 << 28).unwrap();
    assert_eq!(drawing.pages.len(), 2);
    for unwanted in [
        class::REFERENCE_UNRESOLVED,
        class::DI_UNRESOLVED,
        class::ID_REPEATED,
        class::DEPICTED_TWICE,
        class::BOUNDS_INVALID,
        class::EDGE_PATH_INVALID,
        class::ELEMENT_UNSUPPORTED,
        class::NOT_DEPICTED,
        class::DETAILS_LEFT_OUT,
    ] {
        assert!(drawing.notes.get(unwanted).is_none(), "{unwanted}: {:?}", drawing.notes.get(unwanted));
    }
    // One edge stands for the two associations of data that is joined to a flow, which are not told as missing: it is one association, which ends on the flow.
    let on_flows = drawing.pages[0].links.iter().filter(|link| matches!(link.to, End::Flow(_)));
    assert_eq!(on_flows.map(|link| (link.label.id.as_ref(), link.kind)).collect::<Vec<_>>(), [("flow_1_61", LinkKind::Association(Direction::One))]);
}

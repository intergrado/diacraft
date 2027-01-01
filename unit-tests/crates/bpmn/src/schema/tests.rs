use std::collections::BTreeSet;

use super::*;

/// The details that many elements have in common, by their names.
const FLOW_ELEMENT: &str = "auditing monitoring";
const QUANTITIES: &str = "startQuantity completionQuantity";
const ROLES: &str = "humanPerformer performer potentialOwner resourceRole";
const ACTIVITY: &str = "ioSpecification property dataInputAssociation dataOutputAssociation humanPerformer performer potentialOwner resourceRole";
const CALLED: &str = "supportedInterfaceRef ioSpecification ioBinding";
const CATCHING: &str = "property dataOutput dataOutputAssociation outputSet eventDefinitionRef";
const THROWING: &str = "property dataInput dataInputAssociation inputSet eventDefinitionRef";

const EVENT_DEFINITIONS: &str = concat!(
    "cancelEventDefinition compensateEventDefinition conditionalEventDefinition errorEventDefinition escalationEventDefinition ",
    "linkEventDefinition messageEventDefinition signalEventDefinition terminateEventDefinition timerEventDefinition",
);

/// The elements of a choreography and of a conversation, which DiaCraft neither draws nor keeps: the table has their places and no more of them.
const UNDRAWN: [&str; 8] = [
    "callConversation",
    "choreography",
    "conversation",
    "conversationAssociation",
    "conversationLink",
    "globalChoreographyTask",
    "globalConversation",
    "subConversation",
];

/// The list, written down a second time: a row that the table loses, or that comes into it, fails here.
const HOLDERS: [Row; 63] = [
    (
        "definitions",
        &["name expressionLanguage typeLanguage"],
        &[
            "import extension itemDefinition message error signal escalation endPoint interface correlationProperty",
            EVENT_DEFINITIONS,
            "partnerEntity partnerRole relationship",
        ],
    ),
    ("collaboration", &["name isClosed"], &["participantAssociation messageFlowAssociation correlationKey"]),
    ("participant", &["processRef"], &["interfaceRef endPointRef"]),
    ("participantMultiplicity", &["minimum maximum"], &["documentation"]),
    (
        "process",
        &["name processType isClosed isExecutable definitionalCollaborationRef"],
        &[CALLED, FLOW_ELEMENT, "property", ROLES, "correlationSubscription supports"],
    ),
    ("laneSet", &["name"], &["documentation"]),
    ("lane", &["partitionElementRef"], &["partitionElement"]),
    ("task", &[QUANTITIES], &[FLOW_ELEMENT, ACTIVITY]),
    ("serviceTask", &[QUANTITIES, "implementation operationRef"], &[FLOW_ELEMENT, ACTIVITY]),
    ("sendTask", &[QUANTITIES, "implementation operationRef messageRef"], &[FLOW_ELEMENT, ACTIVITY]),
    ("receiveTask", &[QUANTITIES, "implementation operationRef messageRef"], &[FLOW_ELEMENT, ACTIVITY]),
    ("userTask", &[QUANTITIES, "implementation"], &[FLOW_ELEMENT, ACTIVITY, "rendering"]),
    ("manualTask", &[QUANTITIES], &[FLOW_ELEMENT, ACTIVITY]),
    ("scriptTask", &[QUANTITIES, "scriptFormat"], &[FLOW_ELEMENT, ACTIVITY]),
    ("businessRuleTask", &[QUANTITIES, "implementation"], &[FLOW_ELEMENT, ACTIVITY]),
    ("callActivity", &[QUANTITIES, "calledElement"], &[FLOW_ELEMENT, ACTIVITY]),
    ("subProcess", &[QUANTITIES], &[FLOW_ELEMENT, ACTIVITY]),
    ("transaction", &[QUANTITIES, "method"], &[FLOW_ELEMENT, ACTIVITY]),
    ("adHocSubProcess", &[QUANTITIES, "cancelRemainingInstances"], &[FLOW_ELEMENT, ACTIVITY, "completionCondition"]),
    ("globalTask", &["name"], &["documentation", CALLED, ROLES]),
    ("globalManualTask", &["name"], &["documentation", CALLED, ROLES]),
    ("globalUserTask", &["name implementation"], &["documentation", CALLED, ROLES, "rendering"]),
    ("globalScriptTask", &["name scriptLanguage"], &["documentation", CALLED, ROLES, "script"]),
    ("globalBusinessRuleTask", &["name implementation"], &["documentation", CALLED, ROLES]),
    ("standardLoopCharacteristics", &["testBefore loopMaximum"], &["documentation loopCondition"]),
    (
        "multiInstanceLoopCharacteristics",
        &["behavior oneBehaviorEventRef noneBehaviorEventRef"],
        &[
            "documentation loopCardinality loopDataInputRef loopDataOutputRef inputDataItem outputDataItem",
            "complexBehaviorDefinition completionCondition",
        ],
    ),
    ("startEvent", &[], &[FLOW_ELEMENT, CATCHING]),
    ("endEvent", &[], &[FLOW_ELEMENT, THROWING]),
    ("intermediateCatchEvent", &[], &[FLOW_ELEMENT, CATCHING]),
    ("intermediateThrowEvent", &[], &[FLOW_ELEMENT, THROWING]),
    ("boundaryEvent", &[], &[FLOW_ELEMENT, CATCHING]),
    ("cancelEventDefinition", &[], &["documentation"]),
    ("compensateEventDefinition", &["waitForCompletion activityRef"], &["documentation"]),
    ("conditionalEventDefinition", &[], &["documentation condition"]),
    ("errorEventDefinition", &["errorRef"], &["documentation"]),
    ("escalationEventDefinition", &["escalationRef"], &["documentation"]),
    ("linkEventDefinition", &["name"], &["documentation source target"]),
    ("messageEventDefinition", &["messageRef"], &["documentation operationRef"]),
    ("signalEventDefinition", &["signalRef"], &["documentation"]),
    ("terminateEventDefinition", &[], &["documentation"]),
    ("timerEventDefinition", &[], &["documentation timeDate timeDuration timeCycle"]),
    ("exclusiveGateway", &["gatewayDirection"], &[FLOW_ELEMENT]),
    ("inclusiveGateway", &["gatewayDirection"], &[FLOW_ELEMENT]),
    ("parallelGateway", &["gatewayDirection"], &[FLOW_ELEMENT]),
    ("complexGateway", &["gatewayDirection"], &[FLOW_ELEMENT, "activationCondition"]),
    ("eventBasedGateway", &["gatewayDirection eventGatewayType"], &[FLOW_ELEMENT]),
    ("sequenceFlow", &["isImmediate"], &[FLOW_ELEMENT]),
    ("conditionExpression", &["evaluatesToTypeRef"], &["documentation"]),
    ("messageFlow", &["messageRef"], &[]),
    ("association", &[], &[]),
    ("dataInputAssociation", &[], &["sourceRef targetRef transformation assignment"]),
    ("dataOutputAssociation", &[], &["sourceRef targetRef transformation assignment"]),
    ("dataObjectReference", &["itemSubjectRef"], &[FLOW_ELEMENT]),
    ("dataObject", &["name itemSubjectRef"], &["documentation", FLOW_ELEMENT, "dataState"]),
    ("dataInput", &["itemSubjectRef"], &[]),
    ("dataOutput", &["itemSubjectRef"], &[]),
    ("dataStoreReference", &["itemSubjectRef"], &[FLOW_ELEMENT, "dataState"]),
    ("dataStore", &["name capacity isUnlimited itemSubjectRef"], &["documentation dataState"]),
    ("message", &["itemRef"], &[]),
    ("textAnnotation", &["textFormat"], &[]),
    ("group", &[], &[]),
    ("resource", &[], &["documentation resourceParameter"]),
    ("BPMNDiagram", &["documentation"], &[]),
];

/// The children of some elements in the order, each word one place or several that stand side by side.
const ORDERS: [(&str, &str); 12] = [
    ("collaboration", "participant messageFlow association participantAssociation messageFlowAssociation correlationKey"),
    ("participant", "interfaceRef endPointRef participantMultiplicity"),
    (
        "process",
        concat!(
            "supportedInterfaceRef ioSpecification ioBinding auditing monitoring property laneSet task group resourceRole ",
            "correlationSubscription supports",
        ),
    ),
    ("lane", "partitionElement flowNodeRef"),
    ("userTask", "auditing monitoring categoryValueRef incoming outgoing ioSpecification property dataOutputAssociation performer rendering"),
    ("subProcess", "performer standardLoopCharacteristics laneSet sequenceFlow textAnnotation"),
    ("adHocSubProcess", "multiInstanceLoopCharacteristics laneSet task association completionCondition"),
    ("startEvent", "outgoing property dataOutput dataOutputAssociation outputSet timerEventDefinition eventDefinitionRef"),
    ("endEvent", "incoming property dataInput dataInputAssociation inputSet messageEventDefinition eventDefinitionRef"),
    ("dataInputAssociation", "sourceRef targetRef transformation assignment"),
    ("globalUserTask", "supportedInterfaceRef ioSpecification ioBinding potentialOwner rendering"),
    (
        "definitions",
        concat!(
            "import extension itemDefinition message error signal escalation endPoint interface correlationProperty timerEventDefinition ",
            "partnerEntity partnerRole category dataStore resource globalTask collaboration process relationship",
        ),
    ),
];

/// An element with the names of its attributes that are details, and of its children that are, in the order of the schema.
type Row = (&'static str, &'static [&'static str], &'static [&'static str]);

fn words(lists: &[&'static str]) -> Vec<&'static str> {
    lists.iter().flat_map(|list| list.split(' ')).collect()
}

/// The names of the children of `element` that are details, in their order.
fn detail_children(element: &'static Element) -> Vec<&'static str> {
    let names = element.children().flat_map(|child| child.names);
    names.copied().filter(|name| element.detail_child(name).is_some()).collect()
}

#[test]
fn bpmndet_r3_every_element_has_the_details_of_the_list_and_no_other() {
    for (name, attributes, children) in HOLDERS {
        let held = element(name).unwrap_or_else(|| panic!("{name}"));
        let details: Vec<&str> = held.attributes().map(|attribute| attribute.name).filter(|name| held.detail(name).is_some()).collect();
        assert_eq!(details, words(attributes), "the attributes of {name}");
        assert_eq!(detail_children(held), words(children), "the children of {name}");
    }
    assert_eq!(HOLDERS.map(|(name, ..)| name).into_iter().collect::<BTreeSet<_>>().len(), HOLDERS.len());
}

#[test]
fn bpmndet_r23_the_children_stand_in_the_order_of_the_schema_behind_the_notes_and_the_settings() {
    for (name, order) in ORDERS {
        let held = element(name).unwrap();
        let places: Vec<usize> = order.split(' ').map(|child| held.child(child).unwrap_or_else(|| panic!("{child} of {name}")).0).collect();
        assert!(places.is_sorted_by(|a, b| a < b), "{name}: {places:?}");
    }
    let based = elements().iter().filter(|element| element.child("documentation").is_some() && element.name != "extension");
    for held in based {
        assert_eq!(["documentation", "extensionElements"].map(|child| held.child(child).unwrap().0), [0, 1], "{}", held.name);
    }
}

#[test]
fn an_element_is_found_by_its_name_alone() {
    assert!(elements().is_sorted_by(|a, b| a.name < b.name), "a look-up halves the list");
    assert!(elements().iter().all(|one| element(one.name).is_some_and(|found| std::ptr::eq(found, one))));
    for name in ["", "Task", "tasks", "flowNode", "bpmn:task", "~"] {
        assert!(element(name).is_none(), "{name}");
    }
}

/// A walk of an element comes to nothing that the table does not know, and finds one place for each name.
#[test]
fn every_place_leads_on_and_every_name_has_one() {
    for held in elements() {
        let (mut attributes, mut children) = (BTreeSet::new(), BTreeSet::new());
        for attribute in held.attributes() {
            assert!(attributes.insert(attribute.name), "{} of {}", attribute.name, held.name);
            assert!(attribute.usual.is_none_or(|usual| attribute.form.fits(usual)), "{} of {}", attribute.name, held.name);
            assert!(attribute.usual.is_none() || !attribute.is_required, "{} of {}", attribute.name, held.name);
        }
        for child in held.children() {
            assert!(!child.names.is_empty(), "{}", held.name);
            for name in child.names {
                assert!(children.insert(*name), "{name} of {}", held.name);
                let has_none = matches!(child.holds, Holds::Value(_)) || UNDRAWN.contains(name);
                assert_eq!(child.element(name).is_none(), has_none, "{name} of {}", held.name);
            }
        }
        for name in held.besides {
            let is_there = attributes.contains(name) || children.contains(name);
            assert!(is_there, "{name} of {}", held.name);
        }
    }
}

/// A reference asks for an element by the names of its kind. Those of a choreography and of a conversation lead to what DiaCraft does not draw.
#[test]
fn every_kind_of_a_reference_names_elements_of_the_table() {
    let left_out = ["choreography", "globalChoreographyTask", "globalConversation"];
    let as_children: BTreeSet<&str> = elements().iter().flat_map(Element::children).flat_map(|child| child.names).copied().collect();
    for held in elements() {
        let of_values = held.children().filter_map(|child| if let Holds::Value(form) = child.holds { Some(form) } else { None });
        let forms = held.attributes().map(|attribute| attribute.form).chain(of_values);
        for kind in forms.filter_map(|form| if let Form::Open(kind) = form { kind } else { form.leads_to() }) {
            for name in kind.names() {
                assert!(element(name).is_some() || as_children.contains(name) || left_out.contains(name), "{name} of {kind:?}");
                assert!(kind.is_of(name));
            }
            assert_eq!(kind.is_of("nothing"), kind == Kind::Any);
        }
    }
}

/// Only what may say that it is of another type needs this: an expression, a role, and what stands for any element.
#[test]
fn a_type_extends_the_ones_that_the_schema_says_and_no_other() {
    let extends = |name: &str, other: &str| element(name).unwrap().extends(element(other).unwrap());
    assert!(extends("formalExpression", "expression") && !extends("expression", "formalExpression"));
    assert!(extends("potentialOwner", "performer") && extends("performer", "resourceRole") && !extends("resourceRole", "performer"));
    assert!(extends("resource", "baseElement") && !extends("import", "baseElement") && !extends("script", "baseElement"));
    assert!(extends("auditing", "auditing") && !extends("task", "auditing") && !extends("task", "expression"));
}

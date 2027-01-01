//! Every element of the model by its name: what its type is made of, what it holds, and whether the drawing has a row for its notes.

use super::layers::{
    ACTIVITY, AD_HOC, ANNOTATION, ASSIGNED, ASSIGNMENT, BASE, BOUNDARY, CALL, CALLABLE, CATCH, CATEGORY, COLLABORATION, COLLECTION, COMPENSATION,
    COMPLEX, COMPLEX_BEHAVIOR, CONDITIONAL, CORRELATION_KEY, CORRELATION_PROPERTY, DATA_ASSOCIATION, DEFINITIONS_ROOT, DIAGRAM, DIRECTED,
    DOCUMENTATION, ENDS, ERROR_CODE, ERROR_REF, ESCALATION_CODE, ESCALATION_REF, EVENT, EVENT_BASED, EXTENSION, FLOW_ELEMENT, FLOW_NODE, FLOWS,
    GATEWAY, GLOBAL_SCRIPT, GLOBAL_TASK, GROUP, HIDDEN_STATE, IMPLEMENTED, IMPORT, INPUT_SET, INTERFACE, IO_BINDING, IO_SPECIFICATION, ITEM, LANE,
    LANE_SET, LANGUAGE, LINK, LOOP, MANY, MESSAGE, MESSAGE_REF, MULTIPLICITY, NAMED, OBJECT_REFERENCE, OPERATION, OPERATION_REF, OUTPUT_SET,
    PARAMETER, PARAMETER_BINDING, PARTICIPANT, PARTICIPANTS, PARTNER, PROCESS, PROPERTY_BINDING, RECEIVE, RELATIONSHIP, RENDERED, RESOURCE,
    RETRIEVAL, ROLE, SCRIPT, SEQUENCE_FLOW, SERVED, SIGNAL_REF, START, STATE, STORE, STORE_REFERENCE, STRUCTURED, SUB_PROCESS, SUBSCRIPTION, THROW,
    TIMER, TRANSACTION, TYPED, VALUE, WITH_DEFAULT,
};
use super::{Content, Element, Layer};

/// What is a detail on an element that no shape and no page has a row for the notes of.
const NOTES: &[&str] = &["documentation"];

/// The types that others extend and that a detail may say it is of: each with the elements of those others.
pub(super) const EXTENDED: [(&str, &[&str]); 4] = [
    ("expression", &["formalExpression"]),
    ("humanPerformer", &["potentialOwner"]),
    ("performer", &["humanPerformer", "potentialOwner"]),
    ("resourceRole", &["humanPerformer", "performer", "potentialOwner"]),
];

static PLAIN: [&Layer; 1] = [&BASE];
static TASK: [&Layer; 4] = [&BASE, &FLOW_ELEMENT, &FLOW_NODE, &ACTIVITY];
static CATCHES: [&Layer; 5] = [&BASE, &FLOW_ELEMENT, &FLOW_NODE, &EVENT, &CATCH];
static THROWS: [&Layer; 5] = [&BASE, &FLOW_ELEMENT, &FLOW_NODE, &EVENT, &THROW];
static CALLED: [&Layer; 3] = [&BASE, &CALLABLE, &GLOBAL_TASK];
static PORT: [&Layer; 5] = [&BASE, &NAMED, &TYPED, &COLLECTION, &STATE];
static OBJECT: [&Layer; 5] = [&BASE, &FLOW_ELEMENT, &TYPED, &COLLECTION, &HIDDEN_STATE];

/// Every element, in the order of the names.
pub(super) static ELEMENTS: [Element; 110] = [
    known("BPMNDiagram", &[&DIAGRAM]),
    known("adHocSubProcess", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &ACTIVITY, &SUB_PROCESS, &AD_HOC]),
    known("assignment", &[&BASE, &ASSIGNMENT]),
    known("association", &[&BASE, &ENDS, &DIRECTED]),
    known("auditing", &PLAIN),
    known("baseElement", &PLAIN),
    known("boundaryEvent", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &EVENT, &CATCH, &BOUNDARY]),
    known("businessRuleTask", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &ACTIVITY, &IMPLEMENTED]),
    known("callActivity", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &ACTIVITY, &CALL]),
    unshown("cancelEventDefinition", &PLAIN),
    known("category", &[&BASE, &CATEGORY]),
    unshown("categoryValue", &[&BASE, &VALUE]),
    known("collaboration", &[&BASE, &COLLABORATION]),
    unshown("compensateEventDefinition", &[&BASE, &COMPENSATION]),
    known("complexBehaviorDefinition", &[&BASE, &COMPLEX_BEHAVIOR]),
    known("complexGateway", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &GATEWAY, &COMPLEX, &WITH_DEFAULT]),
    Element { name: "conditionExpression", layers: &[&BASE, &LANGUAGE], content: Content::Texts, besides: NOTES },
    unshown("conditionalEventDefinition", &[&BASE, &CONDITIONAL]),
    known("correlationKey", &[&BASE, &CORRELATION_KEY]),
    known("correlationProperty", &[&BASE, &CORRELATION_PROPERTY]),
    known("correlationPropertyBinding", &[&BASE, &PROPERTY_BINDING]),
    known("correlationPropertyRetrievalExpression", &[&BASE, &RETRIEVAL]),
    known("correlationSubscription", &[&BASE, &SUBSCRIPTION]),
    known("dataInput", &PORT),
    known("dataInputAssociation", &[&BASE, &DATA_ASSOCIATION]),
    Element { name: "dataObject", layers: &OBJECT, content: Content::Nothing, besides: &["documentation", "name"] },
    known("dataObjectReference", &[&BASE, &FLOW_ELEMENT, &TYPED, &OBJECT_REFERENCE, &STATE]),
    known("dataOutput", &PORT),
    known("dataOutputAssociation", &[&BASE, &DATA_ASSOCIATION]),
    unshown("dataState", &[&BASE, &NAMED]),
    unshown("dataStore", &[&BASE, &STORE, &TYPED, &HIDDEN_STATE]),
    known("dataStoreReference", &[&BASE, &FLOW_ELEMENT, &TYPED, &STORE_REFERENCE, &HIDDEN_STATE]),
    known("definitions", &[&DEFINITIONS_ROOT]),
    Element { name: "documentation", layers: &[&DOCUMENTATION], content: Content::Words, besides: &[] },
    known("endEvent", &THROWS),
    known("endPoint", &PLAIN),
    known("error", &[&BASE, &NAMED, &ERROR_CODE, &STRUCTURED]),
    unshown("errorEventDefinition", &[&BASE, &ERROR_REF]),
    known("escalation", &[&BASE, &NAMED, &ESCALATION_CODE, &STRUCTURED]),
    unshown("escalationEventDefinition", &[&BASE, &ESCALATION_REF]),
    known("eventBasedGateway", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &GATEWAY, &EVENT_BASED]),
    known("exclusiveGateway", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &GATEWAY, &WITH_DEFAULT]),
    Element { name: "expression", layers: &PLAIN, content: Content::Texts, besides: &[] },
    known("extension", &[&EXTENSION]),
    Element { name: "extensionElements", layers: &[], content: Content::Settings, besides: &[] },
    Element { name: "formalExpression", layers: &[&BASE, &LANGUAGE], content: Content::Texts, besides: &[] },
    unshown("globalBusinessRuleTask", &[&BASE, &CALLABLE, &GLOBAL_TASK, &IMPLEMENTED]),
    unshown("globalManualTask", &CALLED),
    unshown("globalScriptTask", &[&BASE, &CALLABLE, &GLOBAL_TASK, &GLOBAL_SCRIPT]),
    unshown("globalTask", &CALLED),
    unshown("globalUserTask", &[&BASE, &CALLABLE, &GLOBAL_TASK, &RENDERED, &IMPLEMENTED]),
    known("group", &[&BASE, &GROUP]),
    known("humanPerformer", &[&BASE, &ROLE]),
    known("implicitThrowEvent", &THROWS),
    known("import", &[&IMPORT]),
    known("inclusiveGateway", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &GATEWAY, &WITH_DEFAULT]),
    known("inputSet", &[&BASE, &INPUT_SET]),
    known("interface", &[&BASE, &INTERFACE]),
    known("intermediateCatchEvent", &CATCHES),
    known("intermediateThrowEvent", &THROWS),
    known("ioBinding", &[&BASE, &IO_BINDING]),
    known("ioSpecification", &[&BASE, &IO_SPECIFICATION]),
    known("itemDefinition", &[&BASE, &ITEM]),
    known("lane", &[&BASE, &LANE]),
    unshown("laneSet", &[&BASE, &LANE_SET]),
    unshown("linkEventDefinition", &[&BASE, &LINK]),
    known("manualTask", &TASK),
    known("message", &[&BASE, &NAMED, &MESSAGE]),
    unshown("messageEventDefinition", &[&BASE, &MESSAGE_REF, &OPERATION_REF]),
    known("messageFlow", &[&BASE, &NAMED, &ENDS, &MESSAGE_REF]),
    known("messageFlowAssociation", &[&BASE, &FLOWS]),
    known("monitoring", &PLAIN),
    unshown("multiInstanceLoopCharacteristics", &[&BASE, &MANY]),
    known("operation", &[&BASE, &OPERATION]),
    known("outputSet", &[&BASE, &OUTPUT_SET]),
    known("parallelGateway", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &GATEWAY]),
    known("participant", &[&BASE, &PARTICIPANT]),
    known("participantAssociation", &[&BASE, &PARTICIPANTS]),
    unshown("participantMultiplicity", &[&BASE, &MULTIPLICITY]),
    known("partnerEntity", &[&BASE, &PARTNER]),
    known("partnerRole", &[&BASE, &PARTNER]),
    known("performer", &[&BASE, &ROLE]),
    known("potentialOwner", &[&BASE, &ROLE]),
    known("process", &[&BASE, &CALLABLE, &PROCESS]),
    known("property", &[&BASE, &NAMED, &TYPED, &HIDDEN_STATE]),
    known("receiveTask", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &ACTIVITY, &SERVED, &MESSAGE_REF, &RECEIVE]),
    known("relationship", &[&BASE, &RELATIONSHIP]),
    known("rendering", &PLAIN),
    unshown("resource", &[&BASE, &RESOURCE]),
    known("resourceAssignmentExpression", &[&BASE, &ASSIGNED]),
    known("resourceParameter", &[&BASE, &PARAMETER]),
    known("resourceParameterBinding", &[&BASE, &PARAMETER_BINDING]),
    known("resourceRole", &[&BASE, &ROLE]),
    Element { name: "script", layers: &[], content: Content::Words, besides: &[] },
    known("scriptTask", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &ACTIVITY, &SCRIPT]),
    known("sendTask", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &ACTIVITY, &SERVED, &MESSAGE_REF]),
    known("sequenceFlow", &[&BASE, &FLOW_ELEMENT, &SEQUENCE_FLOW]),
    known("serviceTask", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &ACTIVITY, &SERVED]),
    known("signal", &[&BASE, &NAMED, &STRUCTURED]),
    unshown("signalEventDefinition", &[&BASE, &SIGNAL_REF]),
    unshown("standardLoopCharacteristics", &[&BASE, &LOOP]),
    known("startEvent", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &EVENT, &CATCH, &START]),
    known("subProcess", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &ACTIVITY, &SUB_PROCESS]),
    known("task", &TASK),
    unshown("terminateEventDefinition", &PLAIN),
    Element { name: "text", layers: &[], content: Content::Words, besides: &[] },
    known("textAnnotation", &[&BASE, &ANNOTATION]),
    unshown("timerEventDefinition", &[&BASE, &TIMER]),
    known("transaction", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &ACTIVITY, &SUB_PROCESS, &TRANSACTION]),
    known("userTask", &[&BASE, &FLOW_ELEMENT, &FLOW_NODE, &ACTIVITY, &RENDERED, &IMPLEMENTED]),
];

/// An element that the drawing shows, or that stands inside a detail.
const fn known(name: &'static str, layers: &'static [&'static Layer]) -> Element {
    Element { name, layers, content: Content::Nothing, besides: &[] }
}

/// An element whose notes nothing in the drawing has a row for.
const fn unshown(name: &'static str, layers: &'static [&'static Layer]) -> Element {
    Element { name, layers, content: Content::Nothing, besides: NOTES }
}

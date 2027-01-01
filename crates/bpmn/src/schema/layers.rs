//! What each type of the schema adds to the one that it extends: its attributes, and its children in order, each with what it is to the drawing.
//!
//! A child or an attribute that only stands inside a detail is one with it, so it is a detail here too.

use super::Kind::{
    Activity, Any, CategoryValue, Collaboration, CorrelationKey, CorrelationProperty, Data, EndPoint, Escalation, EventDefinition, InputSet,
    Interface, Item, LinkDefinition, Message, MessageFlow, Operation, OutputSet, Participant, Process, Resource, ResourceParameter, Signal,
};
use super::{Attribute, Beside, Child, Form, Holds, Is, Kind, Layer};

/// The type that an element cannot be of itself.
pub(super) const ABSTRACT: &str = "baseElement";

/// Every kind of activity.
pub(super) const ACTIVITIES: &[&str] = &[
    "adHocSubProcess",
    "businessRuleTask",
    "callActivity",
    "manualTask",
    "receiveTask",
    "scriptTask",
    "sendTask",
    "serviceTask",
    "subProcess",
    "task",
    "transaction",
    "userTask",
];

/// The definitions of events.
pub(super) const DEFINITIONS: &[&str] = &[
    "cancelEventDefinition",
    "compensateEventDefinition",
    "conditionalEventDefinition",
    "errorEventDefinition",
    "escalationEventDefinition",
    "linkEventDefinition",
    "messageEventDefinition",
    "signalEventDefinition",
    "terminateEventDefinition",
    "timerEventDefinition",
];

const ARTIFACTS: &[&str] = &["association", "group", "textAnnotation"];
const CONVERSATIONS: &[&str] = &["callConversation", "conversation", "subConversation"];
const EXPRESSIONS: &[&str] = &["expression", "formalExpression"];
const GLOBAL_TASKS: &[&str] = &["globalBusinessRuleTask", "globalManualTask", "globalScriptTask", "globalTask", "globalUserTask"];
const LOOPS: &[&str] = &["multiInstanceLoopCharacteristics", "standardLoopCharacteristics"];
pub(super) const ROLES: &[&str] = &["humanPerformer", "performer", "potentialOwner", "resourceRole"];
/// What a process and a sub-process hold. A data object among them is a detail when nothing refers to it.
const FLOW_ELEMENTS: &[&str] = &[
    "adHocSubProcess",
    "boundaryEvent",
    "businessRuleTask",
    "callActivity",
    "complexGateway",
    "dataObject",
    "dataObjectReference",
    "dataStoreReference",
    "endEvent",
    "eventBasedGateway",
    "exclusiveGateway",
    "inclusiveGateway",
    "intermediateCatchEvent",
    "intermediateThrowEvent",
    "manualTask",
    "parallelGateway",
    "receiveTask",
    "scriptTask",
    "sendTask",
    "sequenceFlow",
    "serviceTask",
    "startEvent",
    "subProcess",
    "task",
    "transaction",
    "userTask",
];

/// The type of an expression, which is one of the language of the file.
const EXPRESSION: Holds = Holds::As("expression");
/// The type of an expression that may name its own language.
const FORMAL: Holds = Holds::As("formalExpression");

/// The name of an element whose shape shows it.
const NAME: Attribute = may("name", Form::Text, Is::Drawn);
/// The flow that is taken when no other is.
const DEFAULT: Attribute = may("default", Form::Bare(Any), Is::Drawn);

pub(super) static BASE: Layer = Layer {
    attributes: &[may("id", Form::Id, Is::Drawn)],
    children: &[many(&["documentation"], Holds::Itself, Is::Drawn), one(&["extensionElements"], Holds::Itself, Is::Settings)],
};

pub(super) static DEFINITIONS_ROOT: Layer = Layer {
    attributes: &[
        may("id", Form::Id, Is::Drawn),
        may("name", Form::Text, Is::Detail),
        must("targetNamespace", Form::Address, Is::Drawn),
        usual("expressionLanguage", Form::Address, "http://www.w3.org/1999/XPath", Is::Detail),
        usual("typeLanguage", Form::Address, "http://www.w3.org/2001/XMLSchema", Is::Detail),
        may("exporter", Form::Text, Is::Left),
        may("exporterVersion", Form::Text, Is::Left),
    ],
    children: &[
        many(&["import"], Holds::Itself, Is::Detail),
        many(&["extension"], Holds::Itself, Is::Detail),
        many(&["itemDefinition"], Holds::Itself, Is::Detail),
        many(&["message"], Holds::Itself, Is::Detail),
        many(&["error"], Holds::Itself, Is::Detail),
        many(&["signal"], Holds::Itself, Is::Detail),
        many(&["escalation"], Holds::Itself, Is::Detail),
        many(&["endPoint"], Holds::Itself, Is::Detail),
        many(&["interface"], Holds::Itself, Is::Detail),
        many(&["correlationProperty"], Holds::Itself, Is::Detail),
        many(DEFINITIONS, Holds::Itself, Is::Detail),
        many(&["partnerEntity"], Holds::Itself, Is::Detail),
        many(&["partnerRole"], Holds::Itself, Is::Detail),
        many(&["category"], Holds::Itself, Is::Drawn),
        many(&["dataStore"], Holds::Itself, Is::Drawn),
        many(&["resource"], Holds::Itself, Is::Drawn),
        many(GLOBAL_TASKS, Holds::Itself, Is::Drawn),
        many(&["choreography", "globalChoreographyTask", "globalConversation"], Holds::Itself, Is::Left),
        many(&["collaboration"], Holds::Itself, Is::Drawn),
        many(&["process"], Holds::Itself, Is::Drawn),
        many(&["relationship"], Holds::Itself, Is::Detail),
    ],
};

pub(super) static IMPORT: Layer = Layer {
    attributes: &[
        must("namespace", Form::Address, Is::Detail),
        must("location", Form::Text, Is::Detail),
        must("importType", Form::Address, Is::Detail),
    ],
    children: &[],
};
pub(super) static EXTENSION: Layer = Layer {
    attributes: &[may("definition", Form::Open(None), Is::Detail), usual("mustUnderstand", Form::Yes, "false", Is::Detail)],
    children: &[many(&["documentation"], Holds::Itself, Is::Detail)],
};
pub(super) static RELATIONSHIP: Layer = Layer {
    attributes: &[must("type", Form::Text, Is::Detail), may("direction", Form::Word(&["None", "Forward", "Backward", "Both"]), Is::Detail)],
    children: &[at_least_one(&["source"], closed(Any), Is::Detail), at_least_one(&["target"], closed(Any), Is::Detail)],
};
pub(super) static DOCUMENTATION: Layer =
    Layer { attributes: &[may("id", Form::Id, Is::Detail), usual("textFormat", Form::Text, "text/plain", Is::Detail)], children: &[] };

pub(super) static COLLABORATION: Layer = Layer {
    attributes: &[may("name", Form::Text, Is::Detail), usual("isClosed", Form::Yes, "false", Is::Detail)],
    children: &[
        many(&["participant"], Holds::Itself, Is::Drawn),
        many(&["messageFlow"], Holds::Itself, Is::Drawn),
        many(ARTIFACTS, Holds::Itself, Is::Drawn),
        many(CONVERSATIONS, Holds::Itself, Is::Left),
        many(&["conversationAssociation"], Holds::Itself, Is::Left),
        many(&["participantAssociation"], Holds::Itself, Is::Detail),
        many(&["messageFlowAssociation"], Holds::Itself, Is::Detail),
        many(&["correlationKey"], Holds::Itself, Is::Detail),
        many(&["choreographyRef"], closed(Collaboration), Is::Left),
        many(&["conversationLink"], Holds::Itself, Is::Left),
    ],
};
pub(super) static PARTICIPANT: Layer = Layer {
    attributes: &[NAME, may("processRef", Form::Closed(Process), Is::Detail)],
    children: &[
        many(&["interfaceRef"], closed(Interface), Is::Detail),
        many(&["endPointRef"], closed(EndPoint), Is::Detail),
        one(&["participantMultiplicity"], Holds::Itself, Is::Drawn),
    ],
};
pub(super) static MULTIPLICITY: Layer =
    Layer { attributes: &[usual("minimum", Form::Int, "0", Is::Detail), usual("maximum", Form::Int, "1", Is::Detail)], children: &[] };
pub(super) static PARTICIPANTS: Layer = Layer {
    attributes: &[],
    children: &[
        exactly_one(&["innerParticipantRef"], closed(Participant), Is::Detail),
        exactly_one(&["outerParticipantRef"], closed(Participant), Is::Detail),
    ],
};
pub(super) static FLOWS: Layer = Layer {
    attributes: &[
        must("innerMessageFlowRef", Form::Closed(MessageFlow), Is::Detail),
        must("outerMessageFlowRef", Form::Closed(MessageFlow), Is::Detail),
    ],
    children: &[],
};
pub(super) static CORRELATION_KEY: Layer = Layer {
    attributes: &[may("name", Form::Text, Is::Detail)],
    children: &[many(&["correlationPropertyRef"], closed(CorrelationProperty), Is::Detail)],
};

/// What a process and a global task have, for something calls them.
pub(super) static CALLABLE: Layer = Layer {
    attributes: &[may("name", Form::Text, Is::Detail)],
    children: &[
        many(&["supportedInterfaceRef"], closed(Interface), Is::Detail),
        one(&["ioSpecification"], Holds::Itself, Is::Detail),
        many(&["ioBinding"], Holds::Itself, Is::Detail),
    ],
};
pub(super) static PROCESS: Layer = Layer {
    attributes: &[
        usual("processType", Form::Word(&["None", "Public", "Private"]), "None", Is::Detail),
        usual("isClosed", Form::Yes, "false", Is::Detail),
        may("isExecutable", Form::Yes, Is::Detail),
        may("definitionalCollaborationRef", Form::Closed(Collaboration), Is::Detail),
    ],
    children: &[
        one(&["auditing"], Holds::Itself, Is::Detail),
        one(&["monitoring"], Holds::Itself, Is::Detail),
        many(&["property"], Holds::Itself, Is::Detail),
        many(&["laneSet"], Holds::Itself, Is::Drawn),
        many(FLOW_ELEMENTS, Holds::Itself, Is::Drawn),
        many(ARTIFACTS, Holds::Itself, Is::Drawn),
        many(ROLES, Holds::Itself, Is::Detail),
        many(&["correlationSubscription"], Holds::Itself, Is::Detail),
        many(&["supports"], closed(Process), Is::Detail),
    ],
};
pub(super) static SUBSCRIPTION: Layer = Layer {
    attributes: &[must("correlationKeyRef", Form::Closed(CorrelationKey), Is::Detail)],
    children: &[many(&["correlationPropertyBinding"], Holds::Itself, Is::Detail)],
};
pub(super) static PROPERTY_BINDING: Layer = Layer {
    attributes: &[must("correlationPropertyRef", Form::Closed(CorrelationProperty), Is::Detail)],
    children: &[exactly_one(&["dataPath"], FORMAL, Is::Detail)],
};
pub(super) static LANE_SET: Layer =
    Layer { attributes: &[may("name", Form::Text, Is::Detail)], children: &[many(&["lane"], Holds::Itself, Is::Drawn)] };
pub(super) static LANE: Layer = Layer {
    attributes: &[NAME, may("partitionElementRef", Form::Closed(Any), Is::Detail)],
    children: &[
        one(&["partitionElement"], Holds::As(ABSTRACT), Is::Detail),
        many(&["flowNodeRef"], bare(Any), Is::Drawn),
        one(&["childLaneSet"], Holds::As("laneSet"), Is::Left),
    ],
};

pub(super) static FLOW_ELEMENT: Layer = Layer {
    attributes: &[NAME],
    children: &[
        one(&["auditing"], Holds::Itself, Is::Detail),
        one(&["monitoring"], Holds::Itself, Is::Detail),
        many(&["categoryValueRef"], closed(CategoryValue), Is::Drawn),
    ],
};
pub(super) static FLOW_NODE: Layer =
    Layer { attributes: &[], children: &[many(&["incoming"], closed(Any), Is::Made), many(&["outgoing"], closed(Any), Is::Made)] };
pub(super) static ACTIVITY: Layer = Layer {
    attributes: &[
        usual("isForCompensation", Form::Yes, "false", Is::Drawn),
        usual("startQuantity", Form::Whole, "1", Is::Detail),
        usual("completionQuantity", Form::Whole, "1", Is::Detail),
        DEFAULT,
    ],
    children: &[
        one(&["ioSpecification"], Holds::Itself, Is::Detail),
        many(&["property"], Holds::Itself, Is::Detail),
        many(&["dataInputAssociation"], Holds::Itself, Is::Detail),
        many(&["dataOutputAssociation"], Holds::Itself, Is::Detail),
        many(ROLES, Holds::Itself, Is::Detail),
        one(LOOPS, Holds::Itself, Is::Drawn),
    ],
};
/// What a task has that a service does.
pub(super) static SERVED: Layer = Layer {
    attributes: &[usual("implementation", Form::Address, "##WebService", Is::Detail), may("operationRef", Form::Closed(Operation), Is::Detail)],
    children: &[],
};
pub(super) static MESSAGE_REF: Layer = Layer { attributes: &[may("messageRef", Form::Closed(Message), Is::Detail)], children: &[] };
pub(super) static RECEIVE: Layer = Layer { attributes: &[usual("instantiate", Form::Yes, "false", Is::Drawn)], children: &[] };
pub(super) static IMPLEMENTED: Layer = Layer { attributes: &[usual("implementation", Form::Address, "##unspecified", Is::Detail)], children: &[] };
pub(super) static RENDERED: Layer = Layer { attributes: &[], children: &[many(&["rendering"], Holds::Itself, Is::Detail)] };
pub(super) static SCRIPT: Layer =
    Layer { attributes: &[may("scriptFormat", Form::Text, Is::Detail)], children: &[one(&["script"], Holds::Itself, Is::Drawn)] };
pub(super) static SUB_PROCESS: Layer = Layer {
    attributes: &[usual("triggeredByEvent", Form::Yes, "false", Is::Drawn)],
    children: &[
        many(&["laneSet"], Holds::Itself, Is::Left),
        many(FLOW_ELEMENTS, Holds::Itself, Is::Drawn),
        many(ARTIFACTS, Holds::Itself, Is::Drawn),
    ],
};
pub(super) static TRANSACTION: Layer = Layer { attributes: &[usual("method", Form::Address, "##Compensate", Is::Detail)], children: &[] };
pub(super) static AD_HOC: Layer = Layer {
    attributes: &[
        usual("cancelRemainingInstances", Form::Yes, "true", Is::Detail),
        may("ordering", Form::Word(&["Parallel", "Sequential"]), Is::Drawn),
    ],
    children: &[one(&["completionCondition"], EXPRESSION, Is::Detail)],
};
pub(super) static CALL: Layer = Layer { attributes: &[may("calledElement", Form::Open(None), Is::Detail)], children: &[] };
pub(super) static GLOBAL_TASK: Layer = Layer { attributes: &[], children: &[many(ROLES, Holds::Itself, Is::Detail)] };
pub(super) static GLOBAL_SCRIPT: Layer =
    Layer { attributes: &[may("scriptLanguage", Form::Address, Is::Detail)], children: &[one(&["script"], Holds::Itself, Is::Detail)] };

pub(super) static LOOP: Layer = Layer {
    attributes: &[usual("testBefore", Form::Yes, "false", Is::Detail), may("loopMaximum", Form::Whole, Is::Detail)],
    children: &[one(&["loopCondition"], EXPRESSION, Is::Detail)],
};
pub(super) static MANY: Layer = Layer {
    attributes: &[
        usual("isSequential", Form::Yes, "false", Is::Drawn),
        usual("behavior", Form::Word(&["None", "One", "All", "Complex"]), "All", Is::Detail),
        may("oneBehaviorEventRef", Form::Closed(EventDefinition), Is::Detail),
        may("noneBehaviorEventRef", Form::Closed(EventDefinition), Is::Detail),
    ],
    children: &[
        one(&["loopCardinality"], EXPRESSION, Is::Detail),
        one(&["loopDataInputRef"], closed(Data), Is::Detail),
        one(&["loopDataOutputRef"], closed(Data), Is::Detail),
        one(&["inputDataItem"], Holds::As("dataInput"), Is::Detail),
        one(&["outputDataItem"], Holds::As("dataOutput"), Is::Detail),
        many(&["complexBehaviorDefinition"], Holds::Itself, Is::Detail),
        one(&["completionCondition"], EXPRESSION, Is::Detail),
    ],
};
pub(super) static COMPLEX_BEHAVIOR: Layer = Layer {
    attributes: &[],
    children: &[exactly_one(&["condition"], FORMAL, Is::Detail), one(&["event"], Holds::As("implicitThrowEvent"), Is::Detail)],
};

pub(super) static EVENT: Layer = Layer { attributes: &[], children: &[many(&["property"], Holds::Itself, Is::Detail)] };
pub(super) static CATCH: Layer = Layer {
    attributes: &[usual("parallelMultiple", Form::Yes, "false", Is::Drawn)],
    children: &[
        many(&["dataOutput"], Holds::Itself, Is::Detail),
        many(&["dataOutputAssociation"], Holds::Itself, Is::Detail),
        one(&["outputSet"], Holds::Itself, Is::Detail),
        many(DEFINITIONS, Holds::Itself, Is::Drawn),
        many(&["eventDefinitionRef"], closed(EventDefinition), Is::Detail),
    ],
};
pub(super) static THROW: Layer = Layer {
    attributes: &[],
    children: &[
        many(&["dataInput"], Holds::Itself, Is::Detail),
        many(&["dataInputAssociation"], Holds::Itself, Is::Detail),
        one(&["inputSet"], Holds::Itself, Is::Detail),
        many(DEFINITIONS, Holds::Itself, Is::Drawn),
        many(&["eventDefinitionRef"], closed(EventDefinition), Is::Detail),
    ],
};
pub(super) static START: Layer = Layer { attributes: &[usual("isInterrupting", Form::Yes, "true", Is::Drawn)], children: &[] };
pub(super) static BOUNDARY: Layer = Layer {
    attributes: &[usual("cancelActivity", Form::Yes, "true", Is::Drawn), must("attachedToRef", Form::Closed(Activity), Is::Drawn)],
    children: &[],
};
pub(super) static COMPENSATION: Layer =
    Layer { attributes: &[may("waitForCompletion", Form::Yes, Is::Detail), may("activityRef", Form::Closed(Activity), Is::Detail)], children: &[] };
pub(super) static CONDITIONAL: Layer = Layer { attributes: &[], children: &[exactly_one(&["condition"], EXPRESSION, Is::Detail)] };
pub(super) static ERROR_REF: Layer = Layer { attributes: &[may("errorRef", Form::Closed(Kind::Error), Is::Detail)], children: &[] };
pub(super) static ESCALATION_REF: Layer = Layer { attributes: &[may("escalationRef", Form::Closed(Escalation), Is::Detail)], children: &[] };
pub(super) static SIGNAL_REF: Layer = Layer { attributes: &[may("signalRef", Form::Closed(Signal), Is::Detail)], children: &[] };
pub(super) static LINK: Layer = Layer {
    attributes: &[must("name", Form::Text, Is::Detail)],
    children: &[many(&["source"], closed(LinkDefinition), Is::Detail), one(&["target"], closed(LinkDefinition), Is::Detail)],
};
pub(super) static OPERATION_REF: Layer = Layer { attributes: &[], children: &[one(&["operationRef"], closed(Operation), Is::Detail)] };
/// The schema lets one of the three stand.
pub(super) static TIMER: Layer = Layer { attributes: &[], children: &[one(&["timeDate", "timeDuration", "timeCycle"], EXPRESSION, Is::Detail)] };

pub(super) static GATEWAY: Layer = Layer {
    attributes: &[usual("gatewayDirection", Form::Word(&["Unspecified", "Converging", "Diverging", "Mixed"]), "Unspecified", Is::Detail)],
    children: &[],
};
pub(super) static WITH_DEFAULT: Layer = Layer { attributes: &[DEFAULT], children: &[] };
pub(super) static COMPLEX: Layer = Layer { attributes: &[], children: &[one(&["activationCondition"], EXPRESSION, Is::Detail)] };
pub(super) static EVENT_BASED: Layer = Layer {
    attributes: &[
        usual("instantiate", Form::Yes, "false", Is::Drawn),
        usual("eventGatewayType", Form::Word(&["Exclusive", "Parallel"]), "Exclusive", Is::Detail),
    ],
    children: &[],
};

pub(super) static SEQUENCE_FLOW: Layer = Layer {
    attributes: &[
        must("sourceRef", Form::Bare(Any), Is::Drawn),
        must("targetRef", Form::Bare(Any), Is::Drawn),
        may("isImmediate", Form::Yes, Is::Detail),
    ],
    children: &[one(&["conditionExpression"], EXPRESSION, Is::Drawn)],
};
pub(super) static LANGUAGE: Layer =
    Layer { attributes: &[may("language", Form::Address, Is::Drawn), may("evaluatesToTypeRef", Form::Open(Some(Item)), Is::Detail)], children: &[] };
/// The two ends of a message flow and of an association.
pub(super) static ENDS: Layer =
    Layer { attributes: &[must("sourceRef", Form::Closed(Any), Is::Drawn), must("targetRef", Form::Closed(Any), Is::Drawn)], children: &[] };
pub(super) static NAMED: Layer = Layer { attributes: &[NAME], children: &[] };
pub(super) static DIRECTED: Layer =
    Layer { attributes: &[usual("associationDirection", Form::Word(&["None", "One", "Both"]), "None", Is::Drawn)], children: &[] };
pub(super) static DATA_ASSOCIATION: Layer = Layer {
    attributes: &[],
    children: &[
        many(&["sourceRef"], bare(Data), Is::Detail),
        exactly_one(&["targetRef"], bare(Data), Is::Detail),
        one(&["transformation"], FORMAL, Is::Detail),
        many(&["assignment"], Holds::Itself, Is::Detail),
    ],
};
pub(super) static ASSIGNMENT: Layer =
    Layer { attributes: &[], children: &[exactly_one(&["from"], EXPRESSION, Is::Detail), exactly_one(&["to"], EXPRESSION, Is::Detail)] };

pub(super) static TYPED: Layer = Layer { attributes: &[may("itemSubjectRef", Form::Closed(Item), Is::Detail)], children: &[] };
pub(super) static COLLECTION: Layer = Layer { attributes: &[usual("isCollection", Form::Yes, "false", Is::Drawn)], children: &[] };
/// The state of data whose shape shows it.
pub(super) static STATE: Layer = Layer { attributes: &[], children: &[one(&["dataState"], Holds::Itself, Is::Drawn)] };
/// The state of data that has no shape, or one that shows none.
pub(super) static HIDDEN_STATE: Layer = Layer { attributes: &[], children: &[one(&["dataState"], Holds::Itself, Is::Detail)] };
pub(super) static OBJECT_REFERENCE: Layer = Layer { attributes: &[may("dataObjectRef", Form::Bare(Data), Is::Drawn)], children: &[] };
pub(super) static STORE_REFERENCE: Layer = Layer { attributes: &[may("dataStoreRef", Form::Closed(Data), Is::Drawn)], children: &[] };
pub(super) static STORE: Layer = Layer {
    attributes: &[may("name", Form::Text, Is::Detail), may("capacity", Form::Whole, Is::Detail), usual("isUnlimited", Form::Yes, "true", Is::Detail)],
    children: &[],
};
pub(super) static IO_SPECIFICATION: Layer = Layer {
    attributes: &[],
    children: &[
        many(&["dataInput"], Holds::Itself, Is::Detail),
        many(&["dataOutput"], Holds::Itself, Is::Detail),
        at_least_one(&["inputSet"], Holds::Itself, Is::Detail),
        at_least_one(&["outputSet"], Holds::Itself, Is::Detail),
    ],
};
pub(super) static IO_BINDING: Layer = Layer {
    attributes: &[
        must("operationRef", Form::Closed(Operation), Is::Detail),
        must("inputDataRef", Form::Bare(Any), Is::Detail),
        must("outputDataRef", Form::Bare(Any), Is::Detail),
    ],
    children: &[],
};
pub(super) static INPUT_SET: Layer = Layer {
    attributes: &[may("name", Form::Text, Is::Detail)],
    children: &[
        many(&["dataInputRefs"], bare(Data), Is::Detail),
        many(&["optionalInputRefs"], bare(Data), Is::Detail),
        many(&["whileExecutingInputRefs"], bare(Data), Is::Detail),
        many(&["outputSetRefs"], bare(OutputSet), Is::Detail),
    ],
};
pub(super) static OUTPUT_SET: Layer = Layer {
    attributes: &[may("name", Form::Text, Is::Detail)],
    children: &[
        many(&["dataOutputRefs"], bare(Data), Is::Detail),
        many(&["optionalOutputRefs"], bare(Data), Is::Detail),
        many(&["whileExecutingOutputRefs"], bare(Data), Is::Detail),
        many(&["inputSetRefs"], bare(InputSet), Is::Detail),
    ],
};

/// A role names a resource and says what it asks of that, or has an expression in place of both.
pub(super) static ROLE: Layer = Layer {
    attributes: &[may("name", Form::Text, Is::Detail)],
    children: &[
        one(&["resourceRef"], closed(Resource), Is::Detail),
        Child { beside: Beside::After, ..many(&["resourceParameterBinding"], Holds::Itself, Is::Detail) },
        Child { beside: Beside::InsteadOf(2), ..one(&["resourceAssignmentExpression"], Holds::Itself, Is::Detail) },
    ],
};
pub(super) static PARAMETER_BINDING: Layer = Layer {
    attributes: &[must("parameterRef", Form::Closed(ResourceParameter), Is::Detail)],
    children: &[exactly_one(EXPRESSIONS, Holds::Itself, Is::Detail)],
};
pub(super) static ASSIGNED: Layer = Layer { attributes: &[], children: &[exactly_one(EXPRESSIONS, Holds::Itself, Is::Detail)] };
pub(super) static RESOURCE: Layer =
    Layer { attributes: &[must("name", Form::Text, Is::Drawn)], children: &[many(&["resourceParameter"], Holds::Itself, Is::Detail)] };
pub(super) static PARAMETER: Layer = Layer {
    attributes: &[may("name", Form::Text, Is::Detail), may("type", Form::Open(Some(Item)), Is::Detail), may("isRequired", Form::Yes, Is::Detail)],
    children: &[],
};

pub(super) static ITEM: Layer = Layer {
    attributes: &[
        may("structureRef", Form::Open(None), Is::Detail),
        usual("isCollection", Form::Yes, "false", Is::Detail),
        usual("itemKind", Form::Word(&["Information", "Physical"]), "Information", Is::Detail),
    ],
    children: &[],
};
pub(super) static MESSAGE: Layer = Layer { attributes: &[may("itemRef", Form::Closed(Item), Is::Detail)], children: &[] };
pub(super) static STRUCTURED: Layer = Layer { attributes: &[may("structureRef", Form::Open(Some(Item)), Is::Detail)], children: &[] };
pub(super) static ERROR_CODE: Layer = Layer { attributes: &[may("errorCode", Form::Text, Is::Detail)], children: &[] };
pub(super) static ESCALATION_CODE: Layer = Layer { attributes: &[may("escalationCode", Form::Text, Is::Detail)], children: &[] };
pub(super) static INTERFACE: Layer = Layer {
    attributes: &[must("name", Form::Text, Is::Detail), may("implementationRef", Form::Open(None), Is::Detail)],
    children: &[at_least_one(&["operation"], Holds::Itself, Is::Detail)],
};
pub(super) static OPERATION: Layer = Layer {
    attributes: &[must("name", Form::Text, Is::Detail), may("implementationRef", Form::Open(None), Is::Detail)],
    children: &[
        exactly_one(&["inMessageRef"], closed(Message), Is::Detail),
        one(&["outMessageRef"], closed(Message), Is::Detail),
        many(&["errorRef"], closed(Kind::Error), Is::Detail),
    ],
};
pub(super) static CORRELATION_PROPERTY: Layer = Layer {
    attributes: &[may("name", Form::Text, Is::Detail), may("type", Form::Open(Some(Item)), Is::Detail)],
    children: &[at_least_one(&["correlationPropertyRetrievalExpression"], Holds::Itself, Is::Detail)],
};
pub(super) static RETRIEVAL: Layer =
    Layer { attributes: &[must("messageRef", Form::Closed(Message), Is::Detail)], children: &[exactly_one(&["messagePath"], FORMAL, Is::Detail)] };
pub(super) static PARTNER: Layer =
    Layer { attributes: &[may("name", Form::Text, Is::Detail)], children: &[many(&["participantRef"], closed(Participant), Is::Detail)] };

pub(super) static ANNOTATION: Layer =
    Layer { attributes: &[usual("textFormat", Form::Text, "text/plain", Is::Detail)], children: &[one(&["text"], Holds::Itself, Is::Drawn)] };
pub(super) static GROUP: Layer = Layer { attributes: &[may("categoryValueRef", Form::Closed(CategoryValue), Is::Drawn)], children: &[] };
pub(super) static CATEGORY: Layer =
    Layer { attributes: &[may("name", Form::Text, Is::Left)], children: &[many(&["categoryValue"], Holds::Itself, Is::Drawn)] };
pub(super) static VALUE: Layer = Layer { attributes: &[may("value", Form::Text, Is::Drawn)], children: &[] };
/// A diagram, whose plane and styles are no elements of the model.
pub(super) static DIAGRAM: Layer = Layer {
    attributes: &[
        may("id", Form::Id, Is::Drawn),
        may("name", Form::Text, Is::Drawn),
        may("documentation", Form::Text, Is::Detail),
        may("resolution", Form::Text, Is::Drawn),
    ],
    children: &[],
};

const fn may(name: &'static str, form: Form, is: Is) -> Attribute {
    Attribute { name, form, usual: None, is_required: false, is }
}

const fn must(name: &'static str, form: Form, is: Is) -> Attribute {
    Attribute { name, form, usual: None, is_required: true, is }
}

const fn usual(name: &'static str, form: Form, value: &'static str, is: Is) -> Attribute {
    Attribute { name, form, usual: Some(value), is_required: false, is }
}

const fn one(names: &'static [&'static str], holds: Holds, is: Is) -> Child {
    Child { names, holds, is_required: false, is_many: false, beside: Beside::Nothing, is }
}

const fn exactly_one(names: &'static [&'static str], holds: Holds, is: Is) -> Child {
    Child { names, holds, is_required: true, is_many: false, beside: Beside::Nothing, is }
}

const fn many(names: &'static [&'static str], holds: Holds, is: Is) -> Child {
    Child { names, holds, is_required: false, is_many: true, beside: Beside::Nothing, is }
}

const fn at_least_one(names: &'static [&'static str], holds: Holds, is: Is) -> Child {
    Child { names, holds, is_required: true, is_many: true, beside: Beside::Nothing, is }
}

const fn closed(kind: Kind) -> Holds {
    Holds::Value(Form::Closed(kind))
}

const fn bare(kind: Kind) -> Holds {
    Holds::Value(Form::Bare(kind))
}

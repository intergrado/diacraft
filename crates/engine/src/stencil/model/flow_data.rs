//! The Shape Data, the menu and the look of a BPMN flow, which every program has: the four flow masters are made with them (`bpmn/tables.rs`, `bpmn.rs`), and a connector that becomes a flow
//! takes them (`family_flowchart/flow_line.rs`). The line, the ends, the ticks and the rows that only one kind has all follow the Shape Data.

use crate::draw::actions::{Behaviour, Literal, Local};
use crate::stencil::dress::{FieldDef, FieldKind};
use crate::stencil::meta::{ActionRow, UserRow, UserValue};

/// The Shape Data of a Sequence Flow. A flow of another kind has the same rows.
pub(in crate::stencil) static DATA_SEQUENCE_FLOW: [FieldDef; 8] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnConnectingObjectType",
        label: "ConnectingObjectType",
        kind: FieldKind::FixedList("Sequence Flow;Message Flow;Association"),
        value: "Sequence Flow",
        prompt: "",
    },
    FieldDef { row: "BpmnConditionType", label: "ConditionType", kind: FieldKind::FixedList("None;Expression;Default"), value: "None", prompt: "" },
    FieldDef { row: "BpmnDirection", label: "Direction", kind: FieldKind::FixedList("None;One;Both"), value: "One", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Connecting Object",
        prompt: "",
    },
];

/// The menu of a flow: its kind, and the condition or the direction that one kind has.
pub(in crate::stencil) static ACTIONS_SEQUENCE_FLOW: [ActionRow; 11] = [
    ActionRow::new("SequenceFlow", "Sequence Flow")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Sequence Flow") }),
    ActionRow::new("MessageFlow", "Message Flow")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Message Flow") }),
    ActionRow::new("Association", "Association")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Association") }),
    ActionRow::new("ConditionType", "Condition Type"),
    ActionRow::new("ConditionNone", "None").does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("None") }),
    ActionRow::new("ConditionExpression", "Conditional")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("Expression") }),
    ActionRow::new("ConditionDefault", "Default").does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("Default") }),
    ActionRow::new("Direction", "Direction").hidden(),
    ActionRow::new("DirectionNone", "None").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("None") }),
    ActionRow::new("DirectionOne", "One").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("One") }),
    ActionRow::new("DirectionBoth", "Both").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("Both") }),
];

/// What says that a shape is a flow.
pub(in crate::stencil) const CATEGORY: UserRow = UserRow { name: "msvShapeCategories", value: UserValue::Text("Connecting Object") };

/// The line of a flow: dashed for a message flow, dotted for an association, else solid. Guarded, so that a format command does not take the notation's pattern away.
pub(in crate::stencil) const FLOW_PATTERN: &str =
    "GUARD(IF(STRSAME(Prop.BpmnConnectingObjectType,\"Message Flow\"),2,IF(STRSAME(Prop.BpmnConnectingObjectType,\"Association\"),3,1)))";

/// The begin end: a message flow's open circle (20), an association's open arrowhead (3) when it points both ways, a sequence flow's diamond (22) or slash (23) by its condition.
pub(in crate::stencil) const FLOW_BEGIN: &str = "IF(STRSAME(Prop.BpmnConnectingObjectType,\"Message Flow\"),20,IF(STRSAME(Prop.BpmnConnectingObjectType,\"Association\"),IF(STRSAME(Prop.BpmnDirection,\"Both\"),3,0),IF(STRSAME(Prop.BpmnConditionType,\"Expression\"),22,IF(STRSAME(Prop.BpmnConditionType,\"Default\"),23,0))))";
/// The end: a message flow's open arrowhead (16), an association's by its direction, a sequence flow's solid arrowhead (4).
pub(in crate::stencil) const FLOW_END: &str = "IF(STRSAME(Prop.BpmnConnectingObjectType,\"Message Flow\"),16,IF(STRSAME(Prop.BpmnConnectingObjectType,\"Association\"),IF(OR(STRSAME(Prop.BpmnDirection,\"One\"),STRSAME(Prop.BpmnDirection,\"Both\")),3,0),4))";

const NOT_A_SEQUENCE_FLOW: &str = "NOT(STRSAME(Prop.BpmnConnectingObjectType,\"Sequence Flow\"))";
const NOT_AN_ASSOCIATION: &str = "NOT(STRSAME(Prop.BpmnConnectingObjectType,\"Association\"))";

/// The items of a flow's menu that belong to one kind: the condition to a sequence flow, the direction to an association.
pub(in crate::stencil) const FLOW_MENU: &[(&str, &str)] = &[
    ("ConditionType", NOT_A_SEQUENCE_FLOW),
    ("ConditionNone", NOT_A_SEQUENCE_FLOW),
    ("ConditionExpression", NOT_A_SEQUENCE_FLOW),
    ("ConditionDefault", NOT_A_SEQUENCE_FLOW),
    ("Direction", NOT_AN_ASSOCIATION),
    ("DirectionNone", NOT_AN_ASSOCIATION),
    ("DirectionOne", NOT_AN_ASSOCIATION),
    ("DirectionBoth", NOT_AN_ASSOCIATION),
];

/// The Shape Data rows that belong to one kind of flow.
pub(in crate::stencil) const FLOW_ROWS: &[(&str, &str)] = &[("BpmnConditionType", NOT_A_SEQUENCE_FLOW), ("BpmnDirection", NOT_AN_ASSOCIATION)];

/// The ticks of the menu.
pub(in crate::stencil) const FLOW_TICKS: &[(&str, &str)] = &[
    ("SequenceFlow", "STRSAME(Prop.BpmnConnectingObjectType,\"Sequence Flow\")"),
    ("MessageFlow", "STRSAME(Prop.BpmnConnectingObjectType,\"Message Flow\")"),
    ("Association", "STRSAME(Prop.BpmnConnectingObjectType,\"Association\")"),
    ("ConditionNone", "STRSAME(Prop.BpmnConditionType,\"None\")"),
    ("ConditionExpression", "STRSAME(Prop.BpmnConditionType,\"Expression\")"),
    ("ConditionDefault", "STRSAME(Prop.BpmnConditionType,\"Default\")"),
    ("DirectionNone", "STRSAME(Prop.BpmnDirection,\"None\")"),
    ("DirectionOne", "STRSAME(Prop.BpmnDirection,\"One\")"),
    ("DirectionBoth", "STRSAME(Prop.BpmnDirection,\"Both\")"),
];

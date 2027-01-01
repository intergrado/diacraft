//! What joins two elements: a sequence flow, or a message flow.

use crate::ids::NodeId;

/// A sequence flow: a token goes along it from one element to the next. Both stand in the same process and the same sub-process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Flow {
    pub from: NodeId,
    pub to: NodeId,
    pub rule: FlowRule,
}

/// What BPMN says of when a flow is taken. Tokens carry no data, so a run decides by probabilities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlowRule {
    /// Every token that leaves the element takes it, unless the element is a gateway that chooses.
    #[default]
    Always,
    /// It is taken when its condition is true.
    Condition,
    /// It is taken when no other is.
    Default,
}

/// A message flow between two elements of the model, of any process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Message {
    pub from: NodeId,
    pub to: NodeId,
}

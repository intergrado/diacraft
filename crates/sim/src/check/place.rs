//! Where something was found.

use crate::ids::{FlowId, NodeId, ProcessId, ResourceId};

/// What a finding or a note is about. The order of the places is the order in which findings are told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    /// The model as a whole, or the scenario.
    Model,
    Process(ProcessId),
    Node(NodeId),
    Flow(FlowId),
    Resource(ResourceId),
}

//! One element of the drawing.

use super::Kind;
use crate::ids::{NodeId, ProcessId};

/// An element: an event, an activity or a gateway.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// The name a person gave it, which may be empty.
    pub name: String,
    pub process: ProcessId,
    /// The embedded sub-process that holds it, or none at the top level of its process.
    pub parent: Option<NodeId>,
    pub kind: Kind,
}

impl Node {
    /// Where its tokens live: its process and the sub-process that holds it. A sequence flow never leaves it.
    pub(crate) fn scope(&self) -> (ProcessId, Option<NodeId>) {
        (self.process, self.parent)
    }
}

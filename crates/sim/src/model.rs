//! The process as it is drawn: elements joined by flows, in plain lists.

mod flow;
mod gateway;
mod kind;
mod node;
mod trigger;

pub use flow::{Flow, FlowRule, Message};
pub use gateway::{Gateway, Unsupported};
pub use kind::{Activity, Kind};
pub use node::Node;
pub use trigger::Trigger;

use crate::ids::{NodeId, Position as _};

/// A model: everything that one run simulates. The order of its lists is the order of every answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Model {
    pub processes: Vec<Process>,
    pub nodes: Vec<Node>,
    /// The sequence flows: the ways a token goes.
    pub flows: Vec<Flow>,
    /// The message flows between two elements of the model.
    pub messages: Vec<Message>,
}

/// A process: one pool, or what stands in no pool.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Process {
    pub name: String,
}

impl Model {
    /// The element `id` names, if there is one.
    pub(crate) fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id.at())
    }

    /// Every element with its id, in order.
    pub(crate) fn each_node(&self) -> impl Iterator<Item = (NodeId, &Node)> + Clone {
        self.nodes.iter().enumerate().map(|(at, node)| (NodeId::of(at), node))
    }
}

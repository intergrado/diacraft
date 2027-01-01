//! The defaults in force at a place of the file, for each kind of object.

use std::sync::Arc;

use crate::graph::Map;

/// The defaults in force at a place of the file, for each kind of object.
#[derive(Clone, Default)]
pub(super) struct Defaults {
    pub(super) graph: Arc<Map>,
    pub(super) node: Arc<Map>,
    pub(super) edge: Arc<Map>,
}

/// The kind of object a default is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Graph,
    Node,
    Edge,
}

impl Defaults {
    pub(super) fn of(&mut self, kind: Kind) -> &mut Arc<Map> {
        match kind {
            Kind::Graph => &mut self.graph,
            Kind::Node => &mut self.node,
            Kind::Edge => &mut self.edge,
        }
    }
}

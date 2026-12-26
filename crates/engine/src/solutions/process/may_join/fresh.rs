//! A shape that a command is about to make and to join with a flow.

use crate::solutions::process::graph::{ElementKind, ProcessGraph, Side};

/// What a shape that is not on the page yet will be, and where it will stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fresh {
    pub(crate) kind: ElementKind,
    /// The pool it will stand in, in `ProcessGraph::pools`; `None` for the pool drawn without a boundary.
    pub(crate) pool: Option<usize>,
    /// The expanded sub-process it will stand in, in `ProcessGraph::elements`.
    pub(crate) scope: Option<usize>,
}

impl Fresh {
    /// A shape of the kind `kind` that the flow from the element `source` leads to. It stands in the pool of its source, and in the scope in which the flow leaves it.
    pub(crate) fn beside(graph: &ProcessGraph, source: usize, kind: ElementKind) -> Fresh {
        let pool = graph.elements.get(source).and_then(|element| element.pool);
        Fresh { kind, pool, scope: graph.scope_on(source, Side::Outgoing) }
    }
}

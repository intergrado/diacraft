//! What of the process each shape of a page is or is in: what a line that is glued to the shape joins.

use std::collections::HashMap;

use super::page_read::PageRead;
use crate::solutions::process::graph::ElementKind;

/// Something of a process that a line can be glued to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Thing {
    /// An element that is no lane and no frame of a pool, in `ProcessGraph::elements`. One of no known kind is among them.
    Element(usize),
    /// A pool, in `ProcessGraph::pools`.
    Pool(usize),
    /// A lane, by the `ID` of its shape.
    Lane(u32),
    /// A flow, by the `ID` of its shape.
    Flow(u32),
}

/// What of the process the shapes of one page are in.
pub(super) struct Things {
    /// For each shape of the page, in its drawing order, the nearest thing upward from it, itself included.
    nearest: Vec<Option<Thing>>,
    /// The first element of a known kind of each `ID`, by its place in `ProcessGraph::elements`.
    elements: HashMap<u32, usize>,
}

impl Things {
    pub(super) fn of(read: &PageRead<'_>) -> Things {
        let graph = &read.graph;
        let mut own: HashMap<u32, Thing> = HashMap::new();
        for (at, pool) in graph.pools.iter().enumerate() {
            own.entry(pool.shape).or_insert(Thing::Pool(at));
        }
        for lane in &graph.lanes {
            own.entry(lane.shape).or_insert(Thing::Lane(lane.shape));
        }
        let mut elements = HashMap::new();
        for (at, element) in graph.elements.iter().enumerate() {
            let thing = if element.kind == ElementKind::Lane { Thing::Lane(element.shape) } else { Thing::Element(at) };
            own.entry(element.shape).or_insert(thing);
            if element.kind != ElementKind::Unknown {
                elements.entry(element.shape).or_insert(at);
            }
        }
        for flow in &graph.flows {
            own.entry(flow.shape).or_insert(Thing::Flow(flow.shape));
        }

        let mut nearest: Vec<Option<Thing>> = Vec::with_capacity(read.shapes.len());
        for held in &read.shapes {
            // A group stands before its members, so that what it is in is known.
            let around = || held.group.and_then(|group| nearest.get(group).copied().flatten());
            nearest.push(own.get(&held.shape.id).copied().or_else(around));
        }
        Things { nearest, elements }
    }

    /// What the shape `shape` of the page `read` is or is in. `None` for one that is in nothing of the process, and for one that is not there.
    pub(super) fn at(&self, read: &PageRead<'_>, shape: u32) -> Option<Thing> {
        self.nearest.get(read.place(shape)?).copied().flatten()
    }

    /// The element that the shape is or is in, a pool or a lane too, in `ProcessGraph::elements`. A flowchart round BPMN elements is a pool and no element.
    pub(super) fn element(&self, read: &PageRead<'_>, shape: u32) -> Option<usize> {
        match self.at(read, shape)? {
            Thing::Element(at) => Some(at).filter(|at| read.graph.elements.get(*at).is_some_and(|element| element.kind != ElementKind::Unknown)),
            Thing::Pool(at) => self.of_pool(read, at),
            Thing::Lane(shape) => self.elements.get(&shape).copied(),
            Thing::Flow(_) => None,
        }
    }

    /// The element that the frame of the pool `pool` is.
    pub(super) fn of_pool(&self, read: &PageRead<'_>, pool: usize) -> Option<usize> {
        self.elements.get(&read.graph.pools.get(pool)?.shape).copied()
    }
}

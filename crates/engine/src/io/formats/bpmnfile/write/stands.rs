//! Where each element, pool and lane of a page stands in the file: the containers of the drawing say it, and never a place on the paper. What the file leaves out
//! is passed over as if it were not there: what stands in a hidden sub-process stands in what holds that.

mod stand;
mod walk;

pub(super) use stand::{Owner, Stand};

use walk::Walk;

use diacraft_bpmn::model::Position;

use crate::solutions::process::graph::{Element, ElementKind, ProcessGraph};

/// Where everything of one page stands.
#[derive(Clone, Debug, Default)]
pub(super) struct Stands {
    /// For each element of the graph, `None` for one that is not in the file.
    pub(super) elements: Vec<Option<Stand>>,
    /// For each pool of the graph where its frame stands, `None` for a hidden one. Its own `pool` and `lane` are none.
    pub(super) pools: Vec<Option<Stand>>,
    /// For each lane of the graph, `None` for a hidden one. The pool in it is the one whose lane it is.
    pub(super) lanes: Vec<Option<Stand>>,
    /// Whether each pool holds an element, a hidden one too.
    pub(super) fills: Vec<bool>,
    /// The lanes that the list of a pool in the file names.
    pub(super) listed: Vec<bool>,
}

impl Stands {
    /// Where the elements, the pools and the lanes of `graph` stand, when `is_hidden` says of the `ID` of a shape whether the layers hide it.
    pub(super) fn of(graph: &ProcessGraph, is_hidden: impl Fn(u32) -> bool) -> Stands {
        let walk = Walk::new(graph, &is_hidden);
        let pools = walk.pools(&is_hidden);
        let mut lister: Vec<Option<usize>> = vec![None; graph.lanes.len()];
        for (at, pool) in graph.pools.iter().enumerate().filter(|(at, _)| pools.get(*at).is_some_and(Option::is_some)) {
            for lane in &pool.lanes {
                if let Some(lister) = lister.get_mut(*lane) {
                    *lister = lister.or(Some(at));
                }
            }
        }
        let lanes = walk.lanes(&is_hidden, &pools, &lister);
        let elements = walk.elements(&pools, &lanes);
        Stands { elements, fills: walk.fills(), pools, lanes, listed: lister.iter().map(Option::is_some).collect() }
    }

    /// Where the element stands, `None` for one that is not in the file.
    pub(super) fn element(&self, at: usize) -> Option<&Stand> {
        self.elements.get(at)?.as_ref()
    }
}

/// The activity that the intermediate event `element` is attached to, in `ProcessGraph::elements`. A start and an end event on the edge of a sub-process stand in it.
pub(super) fn attached_to(element: &Element) -> Option<usize> {
    let ElementKind::Event { position, .. } = element.kind else { return None };
    let is_intermediate = matches!(position, Position::Intermediate | Position::IntermediateNonInterrupting | Position::IntermediateThrowing);
    element.attached_to.filter(|_| is_intermediate)
}

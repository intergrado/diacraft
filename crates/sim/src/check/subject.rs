//! What a check looks at, and what its parts ask of it.

use crate::graph::Graph;
use crate::ids::{NodeId, Position as _};
use crate::level::Level;
use crate::model::{Kind, Model, Node};
use crate::scenario::{NodeData, Scenario, Timing};
use crate::tally;

/// A model with its graph, a scenario whose lists are as long as the model's, and the level that is asked about.
#[derive(Clone, Copy)]
pub(super) struct Subject<'a> {
    pub(super) model: &'a Model,
    pub(super) scenario: &'a Scenario,
    pub(super) graph: &'a Graph,
    pub(super) level: Level,
}

impl<'a> Subject<'a> {
    /// Every element with what the scenario says of it.
    pub(super) fn each(&self) -> impl Iterator<Item = (NodeId, &'a Node, &'a NodeData)> + use<'a> {
        self.model.each_node().zip(&self.scenario.nodes).map(|((id, node), data)| {
            tally::step();
            (id, node, data)
        })
    }

    /// Where the processes begin, with what the scenario says of each.
    pub(super) fn starts(&self) -> impl Iterator<Item = (NodeId, &'a Node, &'a NodeData)> + use<'a> {
        let (model, scenario) = (self.model, self.scenario);
        self.graph.entries(None).iter().filter_map(move |id| {
            tally::step();
            Some((*id, model.node(*id)?, scenario.nodes.get(id.at())?))
        })
    }

    /// Whether an element of this kind does its work in one piece, with a time and needs of its own: any activity but a sub-process that shows its
    /// content.
    pub(super) fn works_itself(&self, id: NodeId, kind: &Kind) -> bool {
        kind.is_work() && self.graph.children(Some(id)).is_empty()
    }

    /// The time between the arrivals at a start, where this level reads it.
    pub(super) fn interval(&self, data: &'a NodeData) -> Option<&'a Timing> {
        data.interval.as_ref().filter(|_| self.level > Level::Validation)
    }

    /// Whether the scenario gives a start any tokens at this level.
    pub(super) fn gets_tokens(&self, data: &'a NodeData) -> bool {
        data.arrivals.map_or_else(|| self.interval(data).is_some(), |arrivals| arrivals > 0)
    }
}

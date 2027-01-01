//! What a run goes by and never changes.

use super::boundary::Edges;
use super::inclusive::Ahead;
use super::race::Races;
use super::ways::Ways;
use crate::graph::Graph;
use crate::ids::{FlowId, NodeId, Position as _};
use crate::level::Level;
use crate::model::{Kind, Model, Node};
use crate::scenario::{NodeData, Scenario, Span, Timing};
use crate::time::Ticks;

/// The process, what is assumed of it, and the level, with what follows from them for every token.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Plan {
    pub(super) model: Model,
    pub(super) scenario: Scenario,
    pub(super) graph: Graph,
    pub(super) level: Level,
    pub(super) ways: Ways,
    pub(super) edges: Edges,
    pub(super) races: Races,
    pub(super) ahead: Ahead,
}

impl Plan {
    pub(super) fn new(model: Model, scenario: Scenario, graph: Graph, level: Level) -> Self {
        let ways = Ways::new(&model, &scenario, &graph);
        let ahead = Ahead::new(&model, &graph);
        let mut plan = Self { model, scenario, graph, level, ways, edges: Edges::default(), races: Races::default(), ahead };
        plan.edges = Edges::new(&plan);
        plan.races = Races::new(&plan);
        plan
    }

    pub(super) fn node(&self, id: NodeId) -> Option<&Node> {
        self.model.node(id)
    }

    /// Where `flow` leads.
    pub(super) fn to(&self, flow: FlowId) -> Option<NodeId> {
        self.model.flows.get(flow.at()).map(|flow| flow.to)
    }

    pub(super) fn data(&self, id: NodeId) -> Option<&NodeData> {
        self.scenario.nodes.get(id.at())
    }

    /// The time of an activity or an event, where this level reads it.
    pub(super) fn time(&self, id: NodeId) -> Option<&Timing> {
        self.data(id)?.time.as_ref().filter(|_| self.reads_times())
    }

    /// The time between the arrivals at an entry, where this level reads it.
    pub(super) fn interval(&self, id: NodeId) -> Option<&Timing> {
        self.data(id)?.interval.as_ref().filter(|_| self.reads_times())
    }

    pub(super) fn duration(&self) -> Option<Ticks> {
        self.span(self.scenario.duration)
    }

    pub(super) fn warm_up(&self) -> Option<Ticks> {
        self.span(self.scenario.warm_up)
    }

    /// Whether `id` is a sub-process that shows its content. One that shows none is an activity with a time of its own.
    pub(super) fn has_content(&self, id: NodeId) -> bool {
        !self.graph.children(Some(id)).is_empty()
    }

    /// Whether `id` is an activity that waits for a message before it asks for its resources: a receive task to which somebody sends.
    pub(super) fn receives(&self, id: NodeId) -> bool {
        let is_receiver = self.node(id).is_some_and(|node| matches!(&node.kind, Kind::Activity(work) | Kind::SubProcess(work) if work.receives));
        is_receiver && !self.has_content(id) && self.graph.has_sender(id)
    }

    /// Whether `id` is a gateway to which several flows lead. A parallel or an inclusive one joins their tokens.
    pub(super) fn has_several_incoming(&self, id: NodeId) -> bool {
        self.graph.incoming(id).len() > 1
    }

    pub(super) fn reads_times(&self) -> bool {
        self.level >= Level::Time
    }

    fn span(&self, span: Option<Span>) -> Option<Ticks> {
        span.filter(|_| self.reads_times()).map(|span| Ticks::of(span.value, span.unit))
    }
}

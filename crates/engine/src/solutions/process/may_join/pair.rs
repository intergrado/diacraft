//! The two ends of a flow, and the other flows that they have.

use diacraft_bpmn::model::LinkKind;

use super::end::End;
use super::joined::Joined;
use crate::solutions::process::graph::{Connector, ProcessGraph, Side};

/// A flow that is asked about.
pub(super) struct Pair<'g> {
    pub(super) graph: &'g ProcessGraph,
    /// What it leaves; `None` for a loose end.
    pub(super) from: Option<End>,
    /// What it leads into; `None` for a loose end.
    pub(super) to: Option<End>,
    /// The `ID` of the flow that is being changed: the one asked about takes its place.
    pub(super) except: Option<u32>,
}

impl Pair<'_> {
    /// Both ends; `None` while one of them is loose.
    pub(super) fn both(&self) -> Option<(End, End)> {
        self.from.zip(self.to)
    }

    /// Whether `is_so` of one of the ends that are glued.
    pub(super) fn any(&self, is_so: impl Fn(&End) -> bool) -> bool {
        self.from.iter().chain(&self.to).any(is_so)
    }

    /// Whether the page holds another sequence flow that leaves `end`.
    pub(super) fn has_outgoing(&self, end: &End) -> bool {
        self.outgoing(end).next().is_some()
    }

    /// Whether the page holds another sequence flow that leads into `end`.
    pub(super) fn has_incoming(&self, end: &End) -> bool {
        let leads_in = |flow: &Connector| flow.to.is_some_and(|to| to.element == end.element);
        !end.is_fresh() && self.graph.flows.iter().any(|flow| self.is_another(flow) && leads_in(flow))
    }

    /// What the other sequence flows that leave `end` lead into.
    pub(super) fn led_into(&self, end: &End) -> impl Iterator<Item = End> {
        self.outgoing(end).filter_map(move |flow| End::of(self.graph, Joined::Element(flow.to?.element?), Side::Incoming))
    }

    fn outgoing(&self, end: &End) -> impl Iterator<Item = &Connector> {
        let flows: &[usize] = end.element.map_or(&[], |element| self.graph.outgoing(element));
        flows.iter().filter_map(move |flow| self.graph.flows.get(*flow)).filter(move |flow| self.is_another(flow))
    }

    /// Whether `flow` is a sequence flow, and not the one that is being changed.
    fn is_another(&self, flow: &Connector) -> bool {
        matches!(flow.kind, LinkKind::Sequence(_)) && self.except != Some(flow.shape)
    }
}

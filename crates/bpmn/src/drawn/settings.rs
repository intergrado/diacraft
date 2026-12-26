//! Which settings of other programs each shape, connector and page holds: those of its element, of what stands behind that, and of its figure in the diagram.
//!
//! What a figure shows is drawn as often as diagrams show it, and each time it holds its settings. The technical details of all but the shapes come with them ([`super::details`]).

use crate::model::{Of, Settings};
use crate::raw::{Origin, Owner, Raw, RawDiagram, RawEdge, RawShape};
use crate::resolve::Model;

use super::Shown;
use super::ids::Stands;

impl Model<'_> {
    /// The settings of the shape of the node at `at`, which the diagram draws as `shape` when it has one.
    pub(super) fn node_settings(&mut self, at: usize, shape: Option<&RawShape<'_>>) -> Settings {
        let mut found = Settings::default();
        let Some(node) = self.raw.nodes.get(at).filter(|_| self.raw.kept.is_asked()) else { return found };
        let object = self.object_of(node);
        let stands_for = match (node.origin, node.refers.as_ref().and_then(|refers| self.raw.owner(refers))) {
            (Origin::Step, Some(Owner::GlobalTask(_))) | (Origin::Group, Some(Owner::CategoryValue(_))) => node.refers.and_then(|refers| refers.id),
            _ => None,
        };
        let Raw { nodes, kept, behind, .. } = &mut self.raw;
        if let Some(node) = nodes.get(at) {
            kept.give(&mut found, &node.settings, Some);
        }
        if let Some(object) = object.and_then(|object| nodes.get(object)) {
            kept.give(&mut found, &object.settings, |of| (of == Of::Element).then_some(Of::Behind));
        }
        if let Some(place) = stands_for.and_then(|id| behind.get(id)) {
            kept.give(&mut found, &[*place], Some);
        }
        if let Some(shape) = shape {
            kept.give(&mut found, &shape.settings, Some);
        }
        found
    }

    /// The settings of the connector of the flow at `at`, which the diagram draws as `edge` when it has one, and with an envelope when `has_envelope` says so.
    pub(super) fn link_settings(&mut self, at: usize, edge: Option<&RawEdge<'_>>, has_envelope: bool) -> Settings {
        let mut found = Settings::default();
        let Raw { flows, kept, .. } = &mut self.raw;
        for places in flows.get(at).map(|flow| &flow.settings).into_iter().chain(edge.map(|edge| &edge.settings)) {
            kept.give(&mut found, places, Some);
        }
        self.link_details(at, found, has_envelope)
    }

    /// The settings of data on a sequence flow, which `edge` draws: those of the data associations at `associations` that it stands for, each with the part that it is.
    pub(super) fn data_settings(&mut self, associations: &[(usize, Of)], edge: &RawEdge<'_>) -> Settings {
        let mut found = Settings::default();
        let Raw { flows, kept, .. } = &mut self.raw;
        for (at, part) in associations {
            if let Some(flow) = flows.get(*at) {
                kept.give(&mut found, &flow.settings, |of| (of == Of::Element).then_some(*part));
            }
        }
        kept.give(&mut found, &edge.settings, Some);
        self.data_details(associations, found)
    }

    /// The settings of the lane at `at`, which the diagram draws as `shape` when it has one.
    pub(super) fn lane_settings(&mut self, at: usize, shape: Option<&RawShape<'_>>) -> Settings {
        let mut found = Settings::default();
        let Raw { lanes, kept, .. } = &mut self.raw;
        for places in lanes.get(at).map(|lane| &lane.settings).into_iter().chain(shape.map(|shape| &shape.settings)) {
            kept.give(&mut found, places, Some);
        }
        self.lane_details(at, found)
    }

    /// The settings of the pool of the process at `process` for the participant at `participant`, which the diagram draws as `shape`. Each may be missing.
    pub(super) fn pool_settings(
        &mut self,
        participant: Option<usize>,
        process: Option<usize>,
        shape: Option<&RawShape<'_>>,
        shown: &Shown,
    ) -> Settings {
        let mut found = Settings::default();
        let Raw { participants, processes, kept, .. } = &mut self.raw;
        let of_participant = participant.and_then(|at| participants.get(at)).map(|one| &one.settings);
        let of_process = process.and_then(|at| processes.get(at)).map(|one| &one.settings);
        for places in of_participant.into_iter().chain(of_process).chain(shape.map(|shape| &shape.settings)) {
            kept.give(&mut found, places, Some);
        }
        self.pool_details(participant, process, found, shown)
    }

    /// The settings of the page of `diagram`, when it has one, for what the page stands for.
    pub(super) fn page_settings(&mut self, diagram: Option<&RawDiagram<'_>>, stands: Stands, shown: &Shown) -> Settings {
        let mut found = Settings::default();
        let Raw { collaborations, processes, kept, .. } = &mut self.raw;
        let collaboration = stands.collaboration.and_then(|at| collaborations.get(at)).map(|one| &one.settings);
        let process = stands.process.and_then(|at| processes.get(at)).map(|one| &one.settings);
        for places in diagram.map(|diagram| &diagram.settings).into_iter().chain(collaboration).chain(process) {
            kept.give(&mut found, places, Some);
        }
        self.page_details(diagram, stands, found, shown)
    }
}

//! A process, and what a process or a sub-process holds.

use super::contents::is_port;
use super::model::{Key, Lane, LaneSet, Node, NodeKind, Process, Scope};
use super::part::Part;
use super::says::Says;
use super::writer::Writer;

impl Writer<'_> {
    pub(super) fn process(&mut self, process: &Process) {
        let common = &process.common;
        let says = Says { page_rows: &process.page_rows, ..Says::of(common) };
        let attributes = |writer: &mut Self| {
            writer.out.said("name", &common.name);
            writer.out.attribute("isExecutable", is_executable(common.key));
            if let Some(is_public) = process.is_public {
                writer.out.attribute("processType", if is_public { "Public" } else { "Private" });
            }
        };
        self.model("bpmn:process", (common.key, Part::Itself), says, attributes, |writer| {
            writer.process_data(process);
            writer.scope(&process.content, common.key);
        });
    }

    /// Writes what the process or sub-process `of` holds: its lanes, its flow nodes, its data, its sequence flows and its artifacts.
    pub(super) fn scope(&mut self, scope: &Scope, of: Key) {
        for (at, set) in scope.lanes.iter().enumerate() {
            self.lane_set(set, of, at);
        }
        for node in &scope.nodes {
            self.node(node);
        }
        self.data_objects(of);
        for data in scope.data.iter().filter(|data| !is_port(data)) {
            self.data_reference(data);
        }
        for flow in &scope.flows {
            self.sequence_flow(flow);
        }
        for artifact in &scope.artifacts {
            self.artifact(artifact);
        }
    }

    fn node(&mut self, node: &Node) {
        match node.kind {
            NodeKind::Activity { .. } => self.activity(node),
            NodeKind::Event { .. } => self.event(node),
            NodeKind::Gateway(gateway) => self.gateway(node, gateway),
        }
    }

    fn lane_set(&mut self, set: &LaneSet, of: Key, at: usize) {
        self.model(
            "bpmn:laneSet",
            (of, Part::Lanes(at)),
            Says::default(),
            |writer| writer.out.said("name", &set.name),
            |writer| {
                for lane in &set.lanes {
                    writer.lane(lane);
                }
            },
        );
    }

    fn lane(&mut self, lane: &Lane) {
        let common = &lane.common;
        self.model(
            "bpmn:lane",
            (common.key, Part::Itself),
            Says::of(common),
            |writer| writer.out.said("name", &common.name),
            |writer| {
                for member in &lane.members {
                    writer.refer_in("bpmn:flowNodeRef", (*member, Part::Itself));
                }
            },
        );
    }
}

/// Whether the process of `key` says that it can run. A drawing does not say how a process runs, so none does.
fn is_executable(_: Key) -> &'static str {
    "false"
}

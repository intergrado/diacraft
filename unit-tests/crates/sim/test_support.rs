//! Processes for the unit tests of this crate: a model and its scenario, whose lists grow together.

use crate::ids::Position;
use crate::{
    Activity, Finding, Flow, FlowId, FlowRule, How, Kind, Level, Message, Model, Need, Needs, Node, NodeData, NodeId, Process, ProcessId, Resource,
    ResourceId, Scenario, TimeUnit, Timing, Trigger, check,
};

/// A process under construction. It has one pool, `Orders`, and its scenario counts in minutes.
#[derive(Clone, Debug)]
pub(crate) struct Draft {
    pub(crate) model: Model,
    pub(crate) scenario: Scenario,
}

impl Draft {
    pub(crate) fn new() -> Self {
        let scenario =
            Scenario { unit: TimeUnit::Minute, duration: None, warm_up: None, seed: 1, nodes: Vec::new(), flows: Vec::new(), resources: Vec::new() };
        let mut draft = Self { model: Model::default(), scenario };
        draft.process("Orders");
        draft
    }

    /// `Order received`, with one arrival, then `Check` of one minute, then `Done`: nothing to find at the first two levels.
    pub(crate) fn sound() -> (Self, NodeId, NodeId, NodeId) {
        let mut draft = Self::new();
        let start = draft.start("Order received", 1);
        let check = draft.node("Check", task());
        let end = draft.node("Done", Kind::End(Trigger::None));
        draft.data(check).time = Some(minutes(1.0));
        draft.flow(start, check);
        draft.flow(check, end);
        (draft, start, check, end)
    }

    pub(crate) fn process(&mut self, name: &str) -> ProcessId {
        self.model.processes.push(Process { name: name.to_owned() });
        ProcessId::of(self.model.processes.len() - 1)
    }

    pub(crate) fn put(&mut self, process: ProcessId, parent: Option<NodeId>, name: &str, kind: Kind) -> NodeId {
        self.model.nodes.push(Node { name: name.to_owned(), process, parent, kind });
        self.scenario.nodes.push(NodeData::default());
        NodeId::of(self.model.nodes.len() - 1)
    }

    /// An element at the top level of the first process.
    pub(crate) fn node(&mut self, name: &str, kind: Kind) -> NodeId {
        self.put(ProcessId(0), None, name, kind)
    }

    /// An element in the sub-process `parent`.
    pub(crate) fn inside(&mut self, parent: NodeId, name: &str, kind: Kind) -> NodeId {
        let process = self.model.nodes[parent.at()].process;
        self.put(process, Some(parent), name, kind)
    }

    pub(crate) fn start(&mut self, name: &str, arrivals: u32) -> NodeId {
        let start = self.node(name, Kind::Start(Trigger::None));
        self.data(start).arrivals = Some(arrivals);
        start
    }

    pub(crate) fn flow(&mut self, from: NodeId, to: NodeId) -> FlowId {
        self.share(from, to, None)
    }

    pub(crate) fn share(&mut self, from: NodeId, to: NodeId, share: Option<f64>) -> FlowId {
        self.model.flows.push(Flow { from, to, rule: FlowRule::Always });
        self.scenario.flows.push(share);
        FlowId::of(self.model.flows.len() - 1)
    }

    pub(crate) fn message(&mut self, from: NodeId, to: NodeId) {
        self.model.messages.push(Message { from, to });
    }

    pub(crate) fn resource(&mut self, name: &str, quantity: u32) -> ResourceId {
        self.scenario.resources.push(Resource { name: name.to_owned(), quantity, fixed_cost: 0.0, unit_cost: 0.0 });
        ResourceId::of(self.scenario.resources.len() - 1)
    }

    pub(crate) fn data(&mut self, node: NodeId) -> &mut NodeData {
        &mut self.scenario.nodes[node.at()]
    }

    pub(crate) fn needs(&mut self, node: NodeId, how: How, of: &[(ResourceId, u32)]) {
        let of = of.iter().map(|(resource, quantity)| Need { resource: *resource, quantity: *quantity }).collect();
        self.data(node).needs = Some(Needs { how, of });
    }

    /// What the check finds. The model is no refusal.
    pub(crate) fn findings(&self, level: Level) -> Vec<Finding> {
        check(&self.model, &self.scenario, level).unwrap()
    }
}

pub(crate) fn task() -> Kind {
    Kind::Activity(Activity::default())
}

pub(crate) fn sub_process() -> Kind {
    Kind::SubProcess(Activity::default())
}

pub(crate) fn minutes(value: f64) -> Timing {
    Timing { draw: crate::Distribution::Constant(value), unit: TimeUnit::Minute }
}

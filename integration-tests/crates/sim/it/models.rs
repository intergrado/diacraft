//! Processes for the tests of whole runs, among them those of the vectors. All times are in minutes.

use diacraft_sim::{
    Activity, Distribution, Flow, FlowId, FlowRule, Gateway, How, Kind, Level, Message, Model, Move, Need, Needs, Node, NodeData, NodeId, NotRun,
    Process, ProcessId, Resource, ResourceId, Results, Run, Scenario, Span, TimeUnit, Timing, Trigger,
};

/// A process under construction and its scenario, whose lists grow together. Its first pool is `Orders`.
#[derive(Clone, Debug)]
pub struct Draft {
    pub model: Model,
    pub scenario: Scenario,
}

impl Draft {
    pub fn new() -> Self {
        let model = Model { processes: vec![Process { name: "Orders".to_owned() }], ..Model::default() };
        let scenario =
            Scenario { unit: TimeUnit::Minute, duration: None, warm_up: None, seed: 1, nodes: Vec::new(), flows: Vec::new(), resources: Vec::new() };
        Self { model, scenario }
    }

    /// One more pool.
    pub fn pool(&mut self, name: &str) -> ProcessId {
        self.model.processes.push(Process { name: name.to_owned() });
        ProcessId(u32::try_from(self.model.processes.len()).unwrap() - 1)
    }

    fn put(&mut self, process: ProcessId, parent: Option<NodeId>, name: &str, kind: Kind) -> NodeId {
        self.model.nodes.push(Node { name: name.to_owned(), process, parent, kind });
        self.scenario.nodes.push(NodeData::default());
        NodeId(u32::try_from(self.model.nodes.len()).unwrap() - 1)
    }

    /// An element at the top of the first pool.
    pub fn node(&mut self, name: &str, kind: Kind) -> NodeId {
        self.put(ProcessId(0), None, name, kind)
    }

    /// An element at the top of `pool`.
    pub fn node_of(&mut self, pool: ProcessId, name: &str, kind: Kind) -> NodeId {
        self.put(pool, None, name, kind)
    }

    /// An element in the sub-process `parent`.
    pub fn inside(&mut self, parent: NodeId, name: &str, kind: Kind) -> NodeId {
        self.put(self.model.nodes[parent.0 as usize].process, Some(parent), name, kind)
    }

    /// An event on the edge of `on`, and the end event `T` that it leads to. Gives both.
    pub fn edge(&mut self, on: NodeId, trigger: Trigger, interrupts: bool) -> (NodeId, NodeId) {
        let Node { process, parent, .. } = self.model.nodes[on.0 as usize];
        let event = self.put(process, parent, "Edge", Kind::Boundary { on, trigger, interrupts });
        let after = self.put(process, parent, "T", finish());
        self.flow(event, after);
        (event, after)
    }

    /// A start event with that many arrivals, all at once.
    pub fn start(&mut self, name: &str, arrivals: u32) -> NodeId {
        let start = self.node(name, begin());
        self.data(start).arrivals = Some(arrivals);
        start
    }

    /// An activity at the top that takes `time`.
    pub fn task(&mut self, name: &str, time: f64) -> NodeId {
        let task = self.node(name, work());
        self.data(task).time = Some(minutes(time));
        task
    }

    /// An activity at the top of `pool` that takes `time`.
    pub fn task_of(&mut self, pool: ProcessId, name: &str, time: f64) -> NodeId {
        let task = self.node_of(pool, name, work());
        self.data(task).time = Some(minutes(time));
        task
    }

    /// A catching event at the top that has `time`.
    pub fn wait(&mut self, name: &str, trigger: Trigger, time: f64) -> NodeId {
        let event = self.node(name, Kind::Catch(trigger));
        self.data(event).time = Some(minutes(time));
        event
    }

    /// An activity in the sub-process `parent` that takes `time`.
    pub fn task_inside(&mut self, parent: NodeId, name: &str, time: f64) -> NodeId {
        let task = self.inside(parent, name, work());
        self.data(task).time = Some(minutes(time));
        task
    }

    pub fn data(&mut self, node: NodeId) -> &mut NodeData {
        &mut self.scenario.nodes[node.0 as usize]
    }

    pub fn flow(&mut self, from: NodeId, to: NodeId) -> FlowId {
        self.ruled(from, to, FlowRule::Always, None)
    }

    /// A flow with a probability.
    pub fn share(&mut self, from: NodeId, to: NodeId, share: f64) -> FlowId {
        self.ruled(from, to, FlowRule::Always, Some(share))
    }

    pub fn ruled(&mut self, from: NodeId, to: NodeId, rule: FlowRule, share: Option<f64>) -> FlowId {
        self.model.flows.push(Flow { from, to, rule });
        self.scenario.flows.push(share);
        self.last_flow()
    }

    /// A message flow.
    pub fn message(&mut self, from: NodeId, to: NodeId) {
        self.model.messages.push(Message { from, to });
    }

    /// A resource of that many units, which cost nothing.
    pub fn resource(&mut self, name: &str, quantity: u32) -> ResourceId {
        self.scenario.resources.push(Resource { name: name.to_owned(), quantity, fixed_cost: 0.0, unit_cost: 0.0 });
        ResourceId(u32::try_from(self.scenario.resources.len()).unwrap() - 1)
    }

    /// `node` needs that many units of each of `of`: all of them, or any.
    pub fn needs(&mut self, node: NodeId, how: How, of: &[(ResourceId, u32)]) {
        let of = of.iter().map(|(resource, quantity)| Need { resource: *resource, quantity: *quantity }).collect();
        self.data(node).needs = Some(Needs { how, of });
    }

    /// The flow that was made last.
    pub fn last_flow(&self) -> FlowId {
        FlowId(u32::try_from(self.model.flows.len()).unwrap() - 1)
    }

    /// Flows from each of `nodes` to the next.
    pub fn chain(&mut self, nodes: &[NodeId]) {
        for pair in nodes.windows(2) {
            self.flow(pair[0], pair[1]);
        }
    }

    pub fn lasts(&mut self, time: f64) {
        self.scenario.duration = Some(Span { value: time, unit: TimeUnit::Minute });
    }

    pub fn warms_up(&mut self, time: f64) {
        self.scenario.warm_up = Some(Span { value: time, unit: TimeUnit::Minute });
    }

    /// A run that has not taken a step.
    pub fn begun(&self, level: Level) -> Result<Run, NotRun> {
        Run::new(self.model.clone(), self.scenario.clone(), level)
    }

    /// The results of a whole run and all its moves, stepped by `events`.
    pub fn stepped(&self, level: Level, events: u32) -> (Results, Vec<Move>) {
        let mut run = self.begun(level).unwrap();
        run.keep_moves(usize::MAX);
        let mut moves = Vec::new();
        while run.step(events).ended.is_none() {
            moves.extend_from_slice(run.moves());
        }
        moves.extend_from_slice(run.moves());
        (run.results(), moves)
    }

    /// The results of a whole run and all its moves. It is the same run by single events and by a million of them. The level is that of resources
    /// when there are some, else that of times.
    pub fn played(&self) -> (Results, Vec<Move>) {
        let level = if self.scenario.resources.is_empty() { Level::Time } else { Level::Resources };
        let (one, whole) = (self.stepped(level, 1), self.stepped(level, 1_000_000));
        assert_eq!(one, whole);
        whole
    }

    /// The results of a whole run, for one that is too long to keep its moves.
    pub fn results(&self, level: Level) -> Results {
        let mut run = self.begun(level).unwrap();
        while run.step(1_000_000).ended.is_none() {}
        run.results()
    }
}

/// The tokens that came to `node`, and those that were done there.
pub fn counts(results: &Results, node: NodeId) -> (u64, u64) {
    let node = &results.nodes[node.0 as usize];
    (node.started, node.completed)
}

/// The run's length in minutes.
pub fn length(results: &Results) -> f64 {
    results.at.in_unit(TimeUnit::Minute)
}

/// Created, completed, and at the end events of the process `at`.
pub fn process(results: &Results, at: usize) -> (u64, u64, u64) {
    let process = &results.processes[at];
    (process.created, process.completed, process.at_ends)
}

/// How many units of `resource` were taken, and for how many minutes they were held and there.
pub fn units(results: &Results, resource: ResourceId) -> (u64, u128, u128) {
    let resource = &results.resources[resource.0 as usize];
    let minute = u128::from(60_000_000_u64);
    (resource.uses, resource.busy / minute, resource.available / minute)
}

/// When tokens set out on `flow`, in minutes.
pub fn times_on(moves: &[Move], flow: FlowId) -> Vec<f64> {
    moves.iter().filter(|step| step.flow == flow).map(|step| step.at.in_unit(TimeUnit::Minute)).collect()
}

/// The words of the notes, in order.
pub fn notes(results: &Results) -> Vec<&str> {
    results.notes.iter().map(|note| note.words.as_str()).collect()
}

pub fn begin() -> Kind {
    Kind::Start(Trigger::None)
}

pub fn finish() -> Kind {
    Kind::End(Trigger::None)
}

pub fn work() -> Kind {
    Kind::Activity(Activity::default())
}

pub fn sub_process() -> Kind {
    Kind::SubProcess(Activity::default())
}

pub fn exclusive() -> Kind {
    Kind::Gateway(Gateway::Exclusive)
}

pub fn parallel() -> Kind {
    Kind::Gateway(Gateway::Parallel)
}

pub fn inclusive() -> Kind {
    Kind::Gateway(Gateway::Inclusive)
}

/// An event gateway.
pub fn first_event() -> Kind {
    Kind::Gateway(Gateway::Event)
}

/// A task that waits for a message.
pub fn receive() -> Kind {
    Kind::Activity(Activity { receives: true, repeats: false })
}

pub fn signal(name: &str) -> Trigger {
    Trigger::Signal(name.to_owned())
}

pub fn link(name: &str) -> Trigger {
    Trigger::Link(name.to_owned())
}

pub fn minutes(value: f64) -> Timing {
    Timing { draw: Distribution::Constant(value), unit: TimeUnit::Minute }
}

/// Without its resource: Start (2 arrivals, interval 1) → A 60 → End. Gives A and End.
pub fn two_orders() -> (Draft, NodeId, NodeId) {
    let mut draft = Draft::new();
    let start = draft.start("Start", 2);
    draft.data(start).interval = Some(minutes(1.0));
    let (a, end) = (draft.task("A", 60.0), draft.node("End", finish()));
    draft.chain(&[start, a, end]);
    (draft, a, end)
}

/// Start → A → exclusive gateway X with 100 % back to A and an unset flow to End. Gives A and End.
pub fn endless(time: f64) -> (Draft, NodeId, NodeId) {
    let mut draft = Draft::new();
    let start = draft.start("Start", 1);
    let (a, x, end) = (draft.task("A", time), draft.node("X", exclusive()), draft.node("End", finish()));
    draft.chain(&[start, a, x]);
    draft.share(x, a, 1.0);
    draft.flow(x, end);
    (draft, a, end)
}

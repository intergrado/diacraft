//! The law of the simulation for any bytes, and the model and scenario that they stand for. The crate's tests include this file
//! (`integration-tests/crates/sim/it/fuzz.rs`).
//!
//! The first byte picks a shape: elements and flows at random, broken references and wild numbers among them; a ring of so many tasks; or
//! sub-processes in each other. Bytes that are used up read as 0, so any length stands for a model.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::panic, reason = "a broken law must fail the run")]

use diacraft_sim::{
    Activity, Cell, Distribution, Ended, Flow, FlowRule, Gateway, How, Kind, Level, Message, Model, Need, Needs, Node, NodeData, NodeId, Point,
    Process, ProcessId, Resource, ResourceId, Results, Run, Scenario, Span, Spread, TimeUnit, Timing, Trigger, Unsupported, check, tables,
};

/// The most events of one run of the fuzzer.
pub const MOST_EVENTS: u64 = 50_000;

/// The shapes that the first byte picks.
pub const RING: u8 = 2;
pub const NESTED: u8 = 3;

/// The bytes of an input, read one after the other. At the end they read as 0.
struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn u8(&mut self) -> u8 {
        let Some((first, rest)) = self.0.split_first() else { return 0 };
        self.0 = rest;
        *first
    }

    fn u16(&mut self) -> u16 {
        u16::from_le_bytes([self.u8(), self.u8()])
    }

    fn u64(&mut self) -> u64 {
        u64::from_le_bytes([self.u8(), self.u8(), self.u8(), self.u8(), self.u8(), self.u8(), self.u8(), self.u8()])
    }

    /// A number below `n`, or 0 when `n` is 0.
    fn below(&mut self, n: usize) -> usize {
        usize::from(self.u16()) % n.max(1)
    }

    /// Whether this is one of the `of` cases in 256. A used up input says no.
    fn chance(&mut self, of: u8) -> bool {
        u16::from(self.u8()) + u16::from(of) >= 256
    }

    /// A position below `n`, and for one byte in 32 one past it.
    fn place(&mut self, n: usize) -> u32 {
        let past = self.chance(8);
        let at = self.below(n);
        u32::try_from(if past { n + at } else { at }).unwrap_or(u32::MAX)
    }

    /// Mostly a small whole or half number, sometimes one that no value should be.
    fn number(&mut self) -> f64 {
        match self.u8() {
            240 => -1.0,
            241 => f64::NAN,
            242 => f64::INFINITY,
            243 => f64::NEG_INFINITY,
            244 => f64::MAX,
            245 => 1e300,
            246 => 1e-300,
            247 => 1e15,
            248 => -0.0,
            249 => 4_000_000_000.0,
            250 => 0.000_000_5,
            byte => f64::from(byte % 40) * 0.5,
        }
    }

    fn name(&mut self) -> String {
        match self.u8() {
            0..=200 => String::new(),
            250..=255 => "n".repeat(100 + usize::from(self.u16() % 300)),
            byte => format!("s{}", byte % 4),
        }
    }
}

/// The model, the scenario, the level and the events of each step that `data` stands for.
#[must_use]
pub fn build(data: &[u8]) -> (Model, Scenario, Level, u32) {
    let mut bytes = Bytes(data);
    let shape = bytes.u8() % 4;
    let level = [Level::Resources, Level::Time, Level::Validation][usize::from(bytes.u8() % 3)];
    let chunk = 1 + u32::from(bytes.u16() % 2_000);
    let (mut model, mut scenario) = empty(&mut bytes);
    match shape {
        RING => ring(&mut bytes, &mut model, &mut scenario),
        NESTED => nested(&mut bytes, &mut model, &mut scenario),
        _ => at_random(&mut bytes, &mut model, &mut scenario),
    }
    resources(&mut bytes, &mut scenario);
    if bytes.chance(4) {
        scenario.flows.pop();
    }
    if bytes.chance(4) {
        scenario.nodes.pop();
    }
    (model, scenario, level, chunk)
}

/// A model without elements and a scenario with its unit, duration, warm-up and seed.
fn empty(bytes: &mut Bytes) -> (Model, Scenario) {
    let processes = usize::from(bytes.u8() % 4).max(usize::from(bytes.chance(240)));
    let model = Model { processes: (0..processes).map(|at| Process { name: format!("P{at}") }).collect(), ..Model::default() };
    let unit = unit(bytes);
    let duration = bytes.chance(90).then(|| Span { value: bytes.number() * 10.0, unit });
    let warm_up = bytes.chance(30).then(|| Span { value: bytes.number(), unit });
    let scenario = Scenario { unit, duration, warm_up, seed: bytes.u64(), nodes: Vec::new(), flows: Vec::new(), resources: Vec::new() };
    (model, scenario)
}

fn unit(bytes: &mut Bytes) -> TimeUnit {
    use TimeUnit::{Day, Hour, Millisecond, Minute, Second, Year};
    [Minute, Second, Millisecond, Hour, Day, Year][usize::from(bytes.u8() % 6)]
}

fn put(model: &mut Model, scenario: &mut Scenario, node: Node, data: NodeData) {
    model.nodes.push(node);
    scenario.nodes.push(data);
}

fn flow(model: &mut Model, scenario: &mut Scenario, from: usize, to: usize, share: Option<f64>) {
    let id = |at: usize| NodeId(u32::try_from(at).unwrap_or(u32::MAX));
    model.flows.push(Flow { from: id(from), to: id(to), rule: FlowRule::Always });
    scenario.flows.push(share);
}

/// A start event and a ring of as many tasks as the next two bytes say.
fn ring(bytes: &mut Bytes, model: &mut Model, scenario: &mut Scenario) {
    model.processes = vec![Process { name: "Ring".to_owned() }];
    let tasks = usize::from(bytes.u16() % 6_000);
    let time = Some(Timing { draw: Distribution::Constant(bytes.number()), unit: scenario.unit });
    let node = |name: &str, kind| Node { name: name.to_owned(), process: ProcessId(0), parent: None, kind };
    let start = NodeData { arrivals: Some(u32::from(bytes.u8())), ..NodeData::default() };
    put(model, scenario, node("Start", Kind::Start(Trigger::None)), start);
    for at in 0..tasks {
        let data = NodeData { time: time.clone(), ..NodeData::default() };
        put(model, scenario, node("Task", Kind::Activity(Activity::default())), data);
        flow(model, scenario, at, at + 1, None);
    }
    if tasks > 0 {
        flow(model, scenario, tasks, 1, None);
    }
}

/// Sub-processes in each other, as many as the next byte says, the innermost with a task.
fn nested(bytes: &mut Bytes, model: &mut Model, scenario: &mut Scenario) {
    model.processes = vec![Process { name: "Nest".to_owned() }];
    let deep = usize::from(bytes.u8() % 40);
    let start = NodeData { arrivals: Some(1 + u32::from(bytes.u8() % 8)), ..NodeData::default() };
    put(model, scenario, Node { name: "Start".to_owned(), process: ProcessId(0), parent: None, kind: Kind::Start(Trigger::None) }, start);
    let mut parent = None;
    for at in 0..deep {
        let id = NodeId(u32::try_from(model.nodes.len()).unwrap_or(u32::MAX));
        let node = Node { name: format!("Sub{at}"), process: ProcessId(0), parent, kind: Kind::SubProcess(Activity::default()) };
        put(model, scenario, node, NodeData::default());
        if at == 0 {
            flow(model, scenario, 0, 1, None);
        }
        parent = Some(id);
    }
    let task = Node { name: "Work".to_owned(), process: ProcessId(0), parent, kind: Kind::Activity(Activity::default()) };
    let time = Some(Timing { draw: Distribution::Constant(1.0), unit: scenario.unit });
    put(model, scenario, task, NodeData { time, ..NodeData::default() });
}

/// Elements and flows as the bytes say. Most references stay in their scope, and a few lead nowhere or across it.
fn at_random(bytes: &mut Bytes, model: &mut Model, scenario: &mut Scenario) {
    let count = bytes.below(48);
    for at in 0..count {
        let process = ProcessId(bytes.place(model.processes.len()));
        let parent = if bytes.chance(80) { one_of(bytes, model, |node| matches!(node.kind, Kind::SubProcess(_))) } else { None };
        let parent = parent.filter(|parent| model.nodes.get(parent.0 as usize).is_some_and(|around| around.process == process));
        let parent = if bytes.chance(3) { Some(NodeId(bytes.place(at))) } else { parent };
        let mut kind = kind(bytes);
        if let Kind::Boundary { on, .. } = &mut kind {
            let host = one_of(bytes, model, |node| node.kind == Kind::Activity(Activity::default()) && node.parent == parent);
            *on = match host {
                Some(host) if !bytes.chance(3) => host,
                _ => NodeId(bytes.place(count)),
            };
        }
        let node = Node { name: bytes.name(), process, parent, kind };
        let data = data(bytes, scenario.unit);
        put(model, scenario, node, data);
    }
    flows(bytes, model, scenario);
    for _ in 0..bytes.below(9) {
        model.messages.push(Message { from: NodeId(bytes.place(count)), to: NodeId(bytes.place(count)) });
    }
}

/// Flows between elements of one scope, and a few that are broken.
fn flows(bytes: &mut Bytes, model: &mut Model, scenario: &mut Scenario) {
    let count = model.nodes.len();
    for _ in 0..bytes.below(2 * count + 2) {
        let from = bytes.place(count);
        let scope = model.nodes.get(from as usize).map(|node| (node.process, node.parent));
        let to = one_of(bytes, model, |node| Some((node.process, node.parent)) == scope).map_or(from, |node| node.0);
        let to = if bytes.chance(2) { bytes.place(count) } else { to };
        let rule = [FlowRule::Always, FlowRule::Condition, FlowRule::Default][usize::from(bytes.u8() % 3)];
        model.flows.push(Flow { from: NodeId(from), to: NodeId(to), rule });
        let share = bytes.chance(30).then(|| bytes.number() * 0.01);
        scenario.flows.push(share);
    }
}

/// One of the elements that `wanted` picks, by the next bytes.
fn one_of(bytes: &mut Bytes, model: &Model, wanted: impl Fn(&Node) -> bool) -> Option<NodeId> {
    let found: Vec<usize> = (0..model.nodes.len()).filter(|at| model.nodes.get(*at).is_some_and(&wanted)).collect();
    let at = found.get(bytes.below(found.len()))?;
    u32::try_from(*at).ok().map(NodeId)
}

fn trigger(bytes: &mut Bytes) -> Trigger {
    let name = |bytes: &mut Bytes| format!("s{}", bytes.u8() % 3);
    match bytes.u8() % 16 {
        0 | 1 => Trigger::Message,
        2 | 3 => Trigger::Timer,
        4 | 5 => Trigger::Signal(name(bytes)),
        6 => Trigger::Link(name(bytes)),
        7 | 8 => Trigger::Error,
        9 => Trigger::Terminate,
        10 | 11 => Trigger::Other,
        _ => Trigger::None,
    }
}

fn kind(bytes: &mut Bytes) -> Kind {
    let work = |bytes: &mut Bytes| Activity { receives: bytes.chance(30), repeats: bytes.chance(10) };
    if bytes.chance(2) {
        return Kind::Unsupported([Unsupported::MultipleEvent, Unsupported::ComplexGateway][usize::from(bytes.u8() % 2)]);
    }
    let nowhere = NodeId(u32::MAX);
    match bytes.u8() % 32 {
        0 | 1 => Kind::Start(trigger(bytes)),
        2 | 3 => Kind::Catch(trigger(bytes)),
        4 | 5 => Kind::Throw(trigger(bytes)),
        6..=9 => Kind::End(trigger(bytes)),
        10..=12 => Kind::Boundary { on: nowhere, trigger: trigger(bytes), interrupts: bytes.chance(180) },
        13..=16 => Kind::SubProcess(work(bytes)),
        17 | 18 => Kind::Gateway(Gateway::Exclusive),
        19 | 20 => Kind::Gateway(Gateway::Parallel),
        21 | 22 => Kind::Gateway(Gateway::Inclusive),
        23 => Kind::Gateway(Gateway::Event),
        24 => Kind::Activity(work(bytes)),
        _ => Kind::Activity(Activity::default()),
    }
}

fn distribution(bytes: &mut Bytes) -> Distribution {
    let pick = bytes.u8() % 14;
    let (a, b, c, d) = (bytes.number(), bytes.number(), bytes.number(), bytes.number());
    let parts = u32::from(bytes.u8());
    match pick {
        0 => Distribution::Uniform { min: a, max: b },
        1 => Distribution::Triangular { min: a, mode: b, max: c },
        2 => Distribution::Normal { mean: a, deviation: b },
        3 => Distribution::TruncatedNormal { mean: a, deviation: b, min: c, max: d },
        4 => Distribution::LogNormal { mean: a, deviation: b },
        5 => Distribution::Exponential { mean: a },
        6 => Distribution::Erlang { mean: a, k: parts },
        7 => Distribution::Gamma { shape: a, scale: b },
        8 => Distribution::Beta { shape: a, scale: b },
        9 => Distribution::Weibull { shape: a, scale: b },
        10 => Distribution::Poisson { mean: a },
        11 => Distribution::Binomial { trials: parts, probability: b * 0.05 },
        12 => {
            let points = (0..parts % 4).map(|_| Point { share: bytes.number() * 0.05, value: bytes.number() }).collect();
            Distribution::Points { points, between: bytes.chance(128) }
        }
        _ => Distribution::Constant(a),
    }
}

fn timing(bytes: &mut Bytes, unit: TimeUnit) -> Option<Timing> {
    bytes.chance(180).then(|| {
        let draw = if bytes.chance(150) { Distribution::Constant(bytes.number()) } else { distribution(bytes) };
        Timing { draw, unit }
    })
}

fn data(bytes: &mut Bytes, unit: TimeUnit) -> NodeData {
    let arrivals = (!bytes.chance(8)).then(|| if bytes.chance(2) { u32::MAX } else { u32::from(bytes.u8() % 30) });
    let interval = timing(bytes, unit);
    let time = timing(bytes, unit);
    let probability = bytes.chance(60).then(|| bytes.number() * 0.05);
    let needs = bytes.chance(70).then(|| {
        let how = if bytes.chance(128) { How::All } else { How::Any };
        let of = (0..bytes.u8() % 4).map(|_| Need { resource: ResourceId(bytes.place(4)), quantity: u32::from(bytes.u8() % 4) }).collect();
        Needs { how, of }
    });
    let fixed_cost = bytes.chance(60).then(|| bytes.number());
    NodeData { arrivals, interval, time, probability, needs, fixed_cost }
}

fn resources(bytes: &mut Bytes, scenario: &mut Scenario) {
    for at in 0..bytes.below(6) {
        let quantity = if bytes.chance(8) { u32::MAX } else { u32::from(bytes.u8() % 5) };
        let (fixed_cost, unit_cost) = (bytes.number(), bytes.number());
        scenario.resources.push(Resource { name: format!("R{at}"), quantity, fixed_cost, unit_cost });
    }
}

/// Checks the model and scenario of `data`, runs them for at most [`MOST_EVENTS`] events in steps of the input's choosing and asks for the results
/// and the tables, and holds the laws that need no second run. Gives the events of the run, or none when nothing ran.
///
/// Every outcome but a panic, a hang and a broken law is a pass.
pub fn exercise(data: &[u8]) -> Option<u64> {
    let (model, scenario, level, chunk) = build(data);
    let _ = check(&model, &scenario, level);
    let mut run = Run::new(model.clone(), scenario.clone(), level).ok()?;
    run.keep_moves(64);
    let mut events = 0;
    while events < MOST_EVENTS {
        let progress = run.step(chunk.min(u32::try_from(MOST_EVENTS - events).unwrap_or(1)));
        events = progress.events;
        for (at, resource) in scenario.resources.iter().enumerate() {
            let held = run.in_use(ResourceId(u32::try_from(at).unwrap_or(u32::MAX)));
            assert!(level != Level::Resources || held <= resource.quantity, "{held} of {} units are held", resource.quantity);
        }
        assert!(run.moves().len() <= 64 && run.moves().iter().all(|step| step.at.0 <= progress.at.0), "a move is after the clock");
        if progress.ended.is_some() {
            break;
        }
    }
    run.stop();
    let results = run.results();
    holds(&model, &scenario, level, &results);
    for node in 0..model.nodes.len().min(64) {
        let counts = run.counts(NodeId(u32::try_from(node).unwrap_or(u32::MAX)));
        assert!(scenario.warm_up.is_some() || counts.completed + counts.waiting <= counts.started, "{node}: {counts:?}");
    }
    Some(events)
}

/// The laws of one run's results.
fn holds(model: &Model, scenario: &Scenario, level: Level, results: &Results) {
    let length = results.at.0;
    let warmed = scenario.warm_up.is_some() && level > Level::Validation;
    assert!(results.ended.is_some(), "a stopped run has no end");
    if let (Some(duration), true) = (scenario.duration, level > Level::Validation) {
        let most = diacraft_sim::Ticks::of(duration.value, duration.unit).0;
        assert!(length <= most || results.ended != Some(Ended::Duration), "{length} is past the duration {most}");
    }
    assert_eq!((results.nodes.len(), results.flows.len()), (model.nodes.len(), model.flows.len()));
    for node in &results.nodes {
        assert!(warmed || node.completed <= node.started, "{node:?}");
        assert!(node.fixed_cost >= 0.0, "{node:?}");
        in_order(&node.time, length);
        in_order(&node.wait, length);
    }
    for process in &results.processes {
        assert!(warmed || process.completed <= process.created, "{process:?}");
        in_order(&process.time, length);
    }
    for resource in &results.resources {
        assert!(resource.busy <= resource.available, "{resource:?}");
        assert!(resource.utilization.is_none_or(|share| (0.0..=1.0).contains(&share)), "{resource:?}");
        assert!(resource.fixed_cost >= 0.0 && resource.time_cost >= 0.0, "{resource:?}");
    }
    assert!(results.notes.iter().all(|note| !note.words.is_empty()), "{:?}", results.notes);
    for table in tables(model, scenario, results) {
        assert!(table.rows.iter().all(|row| row.len() == table.columns.len()), "{table:?}");
        let numbers = table.rows.iter().flatten().filter_map(|cell| match cell {
            Cell::Time(value) | Cell::Money(value) | Cell::Share(value) => Some(*value),
            _ => None,
        });
        assert!(numbers.clone().all(|value| value >= 0.0), "{table:?}");
    }
}

/// Shortest, average and longest in order, and no time longer than the run.
fn in_order(spread: &Spread, length: u64) {
    if spread.count == 0 {
        return;
    }
    let (least, most) = (spread.least.in_unit(TimeUnit::Millisecond) * 1_000.0, spread.most.in_unit(TimeUnit::Millisecond) * 1_000.0);
    let slack = 1e-9 * most + 1e-3;
    assert!(least <= spread.average + slack && spread.average <= most + slack && spread.deviation >= 0.0, "{spread:?}");
    assert!(spread.least <= spread.most && spread.most.0 <= length, "{spread:?} in a run of {length}");
}

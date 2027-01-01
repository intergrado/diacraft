//! Processes made at random for the laws: 2 to 40 elements of every kind that is simulated, in one or two pools, with sub-processes three deep,
//! events on edges, messages, signals, links, loops and up to five resources. Every one of them passes the check, so a law can run them.

use diacraft_sim::{
    Activity, Distribution, FlowRule, Gateway, How, Kind, Level, NodeId, ProcessId, ResourceId, TimeUnit, Timing, Trigger, Weight, check,
};
use diacraft_testkit_base::rng::SplitMix;

use crate::models::{Draft, begin, finish, minutes};

/// What a made process may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Anything that the check lets pass.
    Any,
    /// Only work that is done whole and can be counted from the moves: constant times, each task with one flow out, every need at once, and no
    /// event that ends another's work.
    Counted,
}

/// Where elements go: a pool, or a sub-process of one.
#[derive(Clone, Copy)]
struct Scope {
    pool: ProcessId,
    parent: Option<NodeId>,
    depth: usize,
}

/// A process under construction, and what of it is waiting to be joined up.
struct Maker {
    draft: Draft,
    rng: SplitMix,
    shape: Shape,
    /// The most elements that the model gets.
    limit: usize,
    resources: Vec<(ResourceId, u32)>,
    /// The elements that wait for a message.
    receivers: Vec<NodeId>,
    links: u32,
}

impl Maker {
    fn new(seed: u64, shape: Shape) -> Self {
        let mut rng = SplitMix(seed);
        let limit = 2 + rng.below(39);
        let mut draft = Draft::new();
        draft.scenario.seed = seed;
        Self { draft, rng, shape, limit, resources: Vec::new(), receivers: Vec::new(), links: 0 }
    }

    fn below(&mut self, n: usize) -> usize {
        self.rng.below(n)
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    fn pick<T: Clone>(&mut self, of: &[T]) -> T {
        let at = self.below(of.len());
        of[at].clone()
    }

    fn len(&self) -> usize {
        self.draft.model.nodes.len()
    }

    /// How many elements may still be made.
    fn room(&self) -> usize {
        self.limit.saturating_sub(self.len())
    }

    fn put(&mut self, scope: Scope, name: &str, kind: Kind) -> NodeId {
        let name = format!("{name}{}", self.len());
        match scope.parent {
            Some(parent) => self.draft.inside(parent, &name, kind),
            None => self.draft.node_of(scope.pool, &name, kind),
        }
    }

    fn resources(&mut self) {
        for at in 0..self.below(6) {
            let quantity = 1 + u32::try_from(self.below(3)).unwrap();
            let id = self.draft.resource(&format!("R{at}"), quantity);
            let (fixed, per_minute) = (self.below(5), self.below(4));
            let resource = &mut self.draft.scenario.resources[id.0 as usize];
            resource.fixed_cost = f64::from(u32::try_from(fixed).unwrap());
            resource.unit_cost = f64::from(u32::try_from(per_minute).unwrap()) * 0.5;
            self.resources.push((id, quantity));
        }
    }

    fn pools(&mut self) {
        let second = self.limit >= 8 && self.chance(40);
        self.pool(ProcessId(0), self.limit.div_ceil(if second { 2 } else { 1 }));
        if second {
            let pool = self.draft.pool("Depot");
            self.pool(pool, self.limit);
        }
    }

    /// The elements of `pool`, at most `till` of the model's.
    fn pool(&mut self, pool: ProcessId, till: usize) {
        let limit = self.limit;
        self.limit = till.max(self.len() + 2).min(limit);
        let scope = Scope { pool, parent: None, depth: 0 };
        let by_message = pool.0 > 0 && self.chance(50);
        let start = self.put(scope, "Start", if by_message { Kind::Start(Trigger::Message) } else { begin() });
        if by_message {
            self.receivers.push(start);
        } else {
            self.arrivals(start);
        }
        self.chain(scope, start);
        self.limit = limit;
    }

    fn arrivals(&mut self, start: NodeId) {
        let arrivals = 1 + u32::try_from(self.below(4)).unwrap();
        let interval = if self.shape == Shape::Counted || self.chance(70) { Some(self.timing(true)) } else { None };
        let data = self.draft.data(start);
        data.arrivals = Some(arrivals);
        data.interval = interval;
    }

    /// Blocks one after the other from `from`, then an end event.
    fn chain(&mut self, scope: Scope, from: NodeId) {
        let mut last = from;
        while self.room() > 1 && self.chance(if scope.depth == 0 { 92 } else { 70 }) {
            last = self.block(scope, last);
        }
        let end = self.end(scope);
        self.draft.flow(last, end);
    }

    fn end(&mut self, scope: Scope) -> NodeId {
        let trigger = match self.below(10) {
            0 => Trigger::Signal(self.pick(&["s0", "s1"]).to_owned()),
            1 => Trigger::Message,
            2 if self.shape == Shape::Any => Trigger::Terminate,
            3 if self.shape == Shape::Any && scope.depth > 0 => Trigger::Error,
            _ => return self.put(scope, "End", finish()),
        };
        self.put(scope, "End", Kind::End(trigger))
    }

    /// One block behind `last`, and the element that the next one follows.
    fn block(&mut self, scope: Scope, last: NodeId) -> NodeId {
        match self.below(12) {
            0..=2 => self.task(scope, last),
            3 => self.event(scope, last),
            4 | 5 if self.room() > 4 => self.split(scope, last),
            6 if self.room() > 5 => self.race(scope, last),
            7 if self.room() > 3 && scope.depth < 3 => self.sub_process(scope, last),
            8 if self.room() > 2 => self.link(scope, last),
            9 if self.room() > 2 => self.repeat(scope, last),
            10 if self.room() > 2 => self.leave_early(scope, last),
            _ => self.task(scope, last),
        }
    }

    /// A time of 0 to 5 minutes, uniform for one in five. A counted process takes constant ones of at least a minute.
    fn timing(&mut self, is_interval: bool) -> Timing {
        let value = f64::from(u32::try_from(self.below(6)).unwrap());
        if self.shape == Shape::Counted {
            return minutes(value.max(1.0));
        }
        if !is_interval && self.chance(20) {
            return Timing { draw: Distribution::Uniform { min: value, max: value + 5.0 }, unit: TimeUnit::Minute };
        }
        minutes(value)
    }

    fn new_task(&mut self, scope: Scope) -> NodeId {
        let receives = self.chance(8);
        let task = self.put(scope, "Task", Kind::Activity(Activity { receives, repeats: false }));
        if receives {
            self.receivers.push(task);
        }
        let time = self.timing(false);
        let cost = f64::from(u32::try_from(self.below(4)).unwrap());
        let data = self.draft.data(task);
        data.time = Some(time);
        data.fixed_cost = Some(cost);
        self.needs(task);
        task
    }

    fn needs(&mut self, task: NodeId) {
        if self.resources.is_empty() || !self.chance(65) {
            return;
        }
        let mut of: Vec<(ResourceId, u32)> = Vec::new();
        for _ in 0..1 + self.below(2) {
            let (resource, quantity) = self.pick(&self.resources.clone());
            if of.iter().any(|(taken, _)| *taken == resource) {
                continue;
            }
            // One in twenty needs more than there is, and waits for ever.
            let more = u32::from(self.chance(5));
            let wanted = 1 + u32::try_from(self.below(quantity as usize)).unwrap() + more * quantity;
            of.push((resource, wanted));
        }
        let how = if self.shape == Shape::Any && self.chance(30) { How::Any } else { How::All };
        self.draft.needs(task, how, &of);
    }

    fn task(&mut self, scope: Scope, last: NodeId) -> NodeId {
        let task = self.new_task(scope);
        self.draft.flow(last, task);
        self.edges(scope, task);
        task
    }

    /// Events on the edge of `host`, each with an end event behind it.
    fn edges(&mut self, scope: Scope, host: NodeId) {
        let many = if self.shape == Shape::Any && self.chance(25) { 1 + self.below(2) } else { 0 };
        for _ in 0..many {
            if self.room() < 3 {
                return;
            }
            let trigger = match self.below(5) {
                0 => Trigger::Timer,
                1 => Trigger::Error,
                2 => Trigger::Signal(self.pick(&["s0", "s1"]).to_owned()),
                3 => Trigger::Message,
                _ => Trigger::Other,
            };
            let interrupts = self.chance(70);
            let event = self.put(scope, "Edge", Kind::Boundary { on: host, trigger: trigger.clone(), interrupts });
            if trigger == Trigger::Message {
                self.receivers.push(event);
            } else if trigger == Trigger::Timer {
                let time = self.timing(false);
                self.draft.data(event).time = Some(time);
            } else {
                // Two that interrupt by chance make no more than 100 % together.
                let share = 0.1 * f64::from(u32::try_from(self.below(6)).unwrap());
                self.draft.data(event).probability = Some(share);
            }
            let after = self.end(scope);
            self.draft.flow(event, after);
        }
    }

    /// An event that waits or tells.
    fn event(&mut self, scope: Scope, last: NodeId) -> NodeId {
        let signal = || Trigger::Signal("s0".to_owned());
        let kind = match self.below(6) {
            0 => Kind::Catch(Trigger::Timer),
            1 => Kind::Catch(signal()),
            2 => Kind::Catch(Trigger::Message),
            3 => Kind::Throw(signal()),
            4 => Kind::Throw(Trigger::Message),
            _ => Kind::Catch(Trigger::None),
        };
        let event = self.put(scope, "Event", kind.clone());
        if kind == Kind::Catch(Trigger::Message) {
            self.receivers.push(event);
        }
        if matches!(kind, Kind::Catch(_)) {
            let time = self.timing(false);
            self.draft.data(event).time = Some(time);
        }
        self.draft.flow(last, event);
        event
    }

    /// A gateway, two or three branches and a gateway that joins them, of the same kind or not.
    fn split(&mut self, scope: Scope, last: NodeId) -> NodeId {
        let kinds = [Gateway::Exclusive, Gateway::Parallel, Gateway::Inclusive];
        let split = self.pick(&kinds);
        let join = if self.chance(85) { split } else { self.pick(&kinds) };
        let from = self.put(scope, "Split", Kind::Gateway(split));
        self.draft.flow(last, from);
        let branches = 2 + self.below(2);
        let mut ends = Vec::new();
        for _ in 0..branches {
            if self.room() < 2 {
                break;
            }
            ends.push(self.new_task(scope));
        }
        let to = self.put(scope, "Join", Kind::Gateway(join));
        if ends.len() < 2 {
            ends.push(from);
        }
        for (at, end) in ends.iter().enumerate() {
            let (rule, share) = self.way_out(split, at, ends.len());
            if *end == from {
                self.draft.ruled(from, to, rule, share);
            } else {
                self.draft.ruled(from, *end, rule, share);
                self.draft.flow(*end, to);
            }
        }
        to
    }

    /// The rule and the probability of the flow `at` of `of` flows out of a gateway.
    fn way_out(&mut self, gateway: Gateway, at: usize, of: usize) -> (FlowRule, Option<f64>) {
        let share = |maker: &mut Self| Some(0.2 * f64::from(u32::try_from(maker.below(6)).unwrap()));
        match gateway {
            Gateway::Exclusive if at == 0 && self.chance(50) => {
                // At most 80 %, so that the others share what is left.
                (FlowRule::Always, Some(0.2 * f64::from(u32::try_from(self.below(5)).unwrap())))
            }
            Gateway::Inclusive if at + 1 == of && self.chance(30) => (FlowRule::Default, None),
            Gateway::Inclusive if self.chance(70) => (FlowRule::Always, share(self)),
            _ => (FlowRule::Always, None),
        }
    }

    /// An event gateway with two or three events behind it, which meet at an exclusive gateway.
    fn race(&mut self, scope: Scope, last: NodeId) -> NodeId {
        let gateway = self.put(scope, "Race", Kind::Gateway(Gateway::Event));
        self.draft.flow(last, gateway);
        let events: Vec<NodeId> = (0..2 + self.below(2)).map_while(|_| (self.room() > 1).then(|| self.racer(scope))).collect();
        let meet = self.put(scope, "Meet", Kind::Gateway(Gateway::Exclusive));
        for event in events {
            self.draft.flow(gateway, event);
            self.draft.flow(event, meet);
        }
        meet
    }

    fn racer(&mut self, scope: Scope) -> NodeId {
        let trigger = match self.below(4) {
            0 => Trigger::Message,
            1 => Trigger::Signal("s1".to_owned()),
            2 => Trigger::Other,
            _ => Trigger::Timer,
        };
        let event = self.put(scope, "Wait", Kind::Catch(trigger.clone()));
        if trigger == Trigger::Message {
            self.receivers.push(event);
        }
        if trigger != Trigger::Other || self.chance(70) {
            let time = self.timing(false);
            self.draft.data(event).time = Some(time);
        }
        event
    }

    fn sub_process(&mut self, scope: Scope, last: NodeId) -> NodeId {
        let around = self.put(scope, "Sub", Kind::SubProcess(Activity::default()));
        self.draft.flow(last, around);
        let inner = Scope { pool: scope.pool, parent: Some(around), depth: scope.depth + 1 };
        let from = if self.chance(70) { self.put(inner, "Start", begin()) } else { self.new_task(inner) };
        self.chain(inner, from);
        self.edges(scope, around);
        around
    }

    /// A thrown link, and behind it the catching one, which the chain goes on from.
    fn link(&mut self, scope: Scope, last: NodeId) -> NodeId {
        let name = format!("l{}", self.links);
        self.links += 1;
        let out = self.put(scope, "Out", Kind::Throw(Trigger::Link(name.clone())));
        self.draft.flow(last, out);
        self.put(scope, "In", Kind::Catch(Trigger::Link(name)))
    }

    /// A gateway behind `last` that goes back to it with 30 %.
    fn repeat(&mut self, scope: Scope, last: NodeId) -> NodeId {
        // A loop back to a gateway or an event could go round without any time passing.
        if !matches!(self.draft.model.nodes[last.0 as usize].kind, Kind::Activity(_)) {
            return self.task(scope, last);
        }
        let again = self.put(scope, "Again", Kind::Gateway(Gateway::Exclusive));
        self.draft.flow(last, again);
        self.draft.share(again, last, 0.3);
        again
    }

    /// An exclusive gateway with one way to an end event.
    fn leave_early(&mut self, scope: Scope, last: NodeId) -> NodeId {
        let gateway = self.put(scope, "Early", Kind::Gateway(Gateway::Exclusive));
        self.draft.flow(last, gateway);
        let end = self.end(scope);
        self.draft.share(gateway, end, 0.2);
        gateway
    }

    /// A message flow to nearly each element that waits for one.
    fn senders(&mut self) {
        for receiver in self.receivers.clone() {
            if self.chance(85) {
                let from = self.below(self.len());
                if from != receiver.0 as usize {
                    self.draft.message(NodeId(u32::try_from(from).unwrap()), receiver);
                }
            }
        }
    }

    /// Up to three flows more, each between two elements of one scope, from the earlier to the later.
    fn more_flows(&mut self) {
        for _ in 0..self.below(4) {
            if self.len() < 3 {
                return;
            }
            let (from, to) = (self.below(self.len()), self.below(self.len()));
            let (from, to) = (NodeId(u32::try_from(from.min(to)).unwrap()), NodeId(u32::try_from(from.max(to)).unwrap()));
            let (a, b) = (&self.draft.model.nodes[from.0 as usize], &self.draft.model.nodes[to.0 as usize]);
            let same_scope = from != to && (a.process, a.parent) == (b.process, b.parent);
            let leads_on = !matches!(a.kind, Kind::Gateway(Gateway::Event)) && !matches!(b.kind, Kind::Boundary { .. });
            let counted = self.shape == Shape::Any || matches!(a.kind, Kind::Gateway(_));
            if same_scope && leads_on && counted {
                self.draft.flow(from, to);
            }
        }
    }
}

/// A process of `seed` of the shape `shape`.
pub fn made(seed: u64, shape: Shape) -> Draft {
    let mut maker = Maker::new(seed, shape);
    maker.resources();
    maker.pools();
    maker.senders();
    maker.more_flows();
    if maker.draft.scenario.duration.is_none() && maker.chance(40) {
        let duration = 20 + maker.below(200);
        maker.draft.lasts(f64::from(u32::try_from(duration).unwrap()));
    }
    let draft = maker.draft;
    let found = check(&draft.model, &draft.scenario, Level::Resources).unwrap_or_else(|refusal| panic!("seed {seed}: {refusal:?}"));
    let stops: Vec<&str> = found.iter().filter(|finding| finding.weight == Weight::Stops).map(|finding| finding.words.as_str()).collect();
    assert!(stops.is_empty(), "seed {seed}: {stops:?}");
    draft
}

/// The made processes hold what the laws are meant for: every kind, both pools, sub-processes three deep, none to five resources, 2 to 40 elements.
#[test]
fn the_made_processes_hold_every_kind() {
    let (mut kinds, mut depth, mut pools, mut resources, mut sizes) =
        (std::collections::BTreeSet::new(), 0, 0, std::collections::BTreeSet::new(), (usize::MAX, 0));
    for seed in 0..500 {
        let draft = made(seed, Shape::Any);
        sizes = (sizes.0.min(draft.model.nodes.len()), sizes.1.max(draft.model.nodes.len()));
        pools = pools.max(draft.model.processes.len());
        resources.insert(draft.scenario.resources.len());
        for node in &draft.model.nodes {
            let mut parent = node.parent;
            let mut deep = 0;
            while let Some(around) = parent {
                (deep, parent) = (deep + 1, draft.model.nodes[around.0 as usize].parent);
            }
            depth = depth.max(deep);
            kinds.insert(label(&node.kind));
        }
    }
    let all = ["boundary", "catch", "end", "exclusive", "inclusive", "parallel", "race", "start", "sub", "throw", "work"];
    assert_eq!(kinds.into_iter().collect::<Vec<_>>(), all);
    assert_eq!((depth, pools, resources.into_iter().collect::<Vec<_>>()), (3, 2, vec![0, 1, 2, 3, 4, 5]));
    assert!(sizes.0 <= 3 && sizes.1 >= 35 && sizes.1 <= 45, "{sizes:?}");
}

fn label(kind: &Kind) -> &'static str {
    match kind {
        Kind::Start(_) => "start",
        Kind::Catch(_) => "catch",
        Kind::Throw(_) => "throw",
        Kind::End(_) => "end",
        Kind::Boundary { .. } => "boundary",
        Kind::Activity(_) => "work",
        Kind::SubProcess(_) => "sub",
        Kind::Gateway(Gateway::Exclusive) => "exclusive",
        Kind::Gateway(Gateway::Parallel) => "parallel",
        Kind::Gateway(Gateway::Inclusive) => "inclusive",
        Kind::Gateway(Gateway::Event) => "race",
        Kind::Unsupported(_) => "other",
    }
}

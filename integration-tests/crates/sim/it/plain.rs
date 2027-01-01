//! A second opinion: the run of the simplest kind written again, without a queue. It looks at every token at every instant, knows sequence flows,
//! exclusive and parallel gateways and one resource, and counts whole minutes. 300 small processes made at random give the same results in it and
//! in the crate.

use diacraft_sim::{Gateway, How, Kind, Level, NodeId, Results, Spread};
use diacraft_testkit_base::rng::SplitMix;

use crate::models::{Draft, exclusive, finish, minutes, parallel};

/// Count, total, least and most of some times in minutes.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Tally(u64, u64, u64, u64);

/// What the runs are held to: for each element its tokens, times and waits, then the flows, the process and the resource.
#[derive(Default, Debug, PartialEq)]
struct Figures {
    nodes: Vec<(u64, u64, Tally, Tally)>,
    flows: Vec<u64>,
    /// Created, completed, times of the arrivals, total time of the tasks.
    process: (u64, u64, Tally, u64),
    /// Units taken, busy minutes, available minutes, and the length of the run.
    clerk: (u64, u64, u64, u64),
}

/// A token at `at`, or a next arrival at a start: when it acts, and the number of the happening that says so.
struct Token {
    /// The sequence flow that it came by.
    via: usize,
    at: usize,
    case: usize,
    doing: Doing,
    came: u64,
    due: u64,
    number: u64,
}

#[derive(Clone, Copy, PartialEq)]
enum Doing {
    Arrives { left: u32 },
    Comes,
    Works,
    Asks,
    Joins,
}

/// The run of the second opinion.
struct Plain<'a> {
    draft: &'a Draft,
    tokens: Vec<Token>,
    choices: Vec<SplitMix>,
    made: u64,
    free: u32,
    now: u64,
    /// When each case began, and whether it has completed.
    cases: Vec<(u64, bool)>,
    figures: Figures,
}

impl Tally {
    fn add(&mut self, time: u64) {
        let Tally(count, total, least, most) = *self;
        *self = Tally(count + 1, total + time, if count == 0 { time } else { least.min(time) }, most.max(time));
    }
}

impl<'a> Plain<'a> {
    fn run(draft: &'a Draft) -> Figures {
        let nodes = draft.model.nodes.len();
        let first = |x: u64| SplitMix(x).next();
        let choices = (0..nodes).map(|n| SplitMix(first(first(draft.scenario.seed) ^ (3 * u64::try_from(n).unwrap() + 2)))).collect();
        let figures = Figures { nodes: vec![Default::default(); nodes], flows: vec![0; draft.model.flows.len()], ..Figures::default() };
        let free = draft.scenario.resources[0].quantity;
        let mut plain = Plain { draft, tokens: Vec::new(), choices, made: 0, free, now: 0, cases: Vec::new(), figures };
        for (at, _) in draft.model.nodes.iter().enumerate().filter(|(_, node)| matches!(node.kind, Kind::Start(_))) {
            let left = draft.scenario.nodes[at].arrivals.unwrap();
            plain.push(at, 0, Doing::Arrives { left }, 0);
        }
        // The next to act is the one whose time comes first, and among those the one made first.
        while let Some(at) = (0..plain.tokens.len())
            .filter(|at| matches!(plain.tokens[*at].doing, Doing::Arrives { .. } | Doing::Comes | Doing::Works))
            .min_by_key(|at| (plain.tokens[*at].due, plain.tokens[*at].number))
        {
            plain.now = plain.tokens[at].due;
            plain.act(at);
        }
        plain.figures.clerk.2 = u64::from(draft.scenario.resources[0].quantity) * plain.now;
        plain.figures.clerk.3 = plain.now;
        plain.figures
    }

    fn push(&mut self, at: usize, case: usize, doing: Doing, due: u64) {
        self.made += 1;
        self.tokens.push(Token { via: 0, at, case, doing, came: self.now, due, number: self.made });
    }

    fn act(&mut self, index: usize) {
        match self.tokens[index].doing {
            Doing::Arrives { left } => {
                let at = self.tokens[index].at;
                self.tokens.swap_remove(index);
                self.figures.process.0 += 1;
                self.cases.push((self.now, false));
                self.figures.nodes[at].0 += 1;
                self.leave(at, self.cases.len() - 1, self.now);
                if left > 1 {
                    let interval = self.draft.scenario.nodes[at].interval.as_ref().map_or(0, whole);
                    self.push(at, 0, Doing::Arrives { left: left - 1 }, self.now + interval);
                }
            }
            Doing::Comes => self.comes(index),
            Doing::Works => self.ends_work(index),
            Doing::Asks | Doing::Joins => {}
        }
    }

    fn comes(&mut self, index: usize) {
        let draft = self.draft;
        let (at, case) = (self.tokens[index].at, self.tokens[index].case);
        self.figures.nodes[at].0 += 1;
        self.tokens[index].came = self.now;
        let incoming = draft.model.flows.iter().filter(|flow| flow.to.0 as usize == at).count();
        match &draft.model.nodes[at].kind {
            Kind::Activity(_) if draft.scenario.nodes[at].needs.is_some() => {
                self.tokens[index].doing = Doing::Asks;
                self.made += 1;
                self.tokens[index].number = self.made;
                self.serve();
            }
            Kind::Activity(_) => self.begin(index),
            Kind::Gateway(Gateway::Parallel) if incoming > 1 => {
                self.tokens[index].doing = Doing::Joins;
                self.join(at, case, incoming);
            }
            Kind::End(_) => {
                self.figures.nodes[at].1 += 1;
                self.figures.nodes[at].2.add(0);
                self.tokens.swap_remove(index);
                self.over(case);
            }
            _ => {
                self.tokens.swap_remove(index);
                self.leave(at, case, self.now);
            }
        }
    }

    /// The first who asked takes a unit while there is one.
    fn serve(&mut self) {
        while let Some(first) = (0..self.tokens.len()).filter(|at| self.tokens[*at].doing == Doing::Asks).min_by_key(|at| self.tokens[*at].number) {
            let need = self.draft.scenario.nodes[self.tokens[first].at].needs.as_ref().unwrap().of[0].quantity;
            if need > self.free {
                return;
            }
            self.free -= need;
            self.figures.clerk.0 += u64::from(need);
            self.begin(first);
        }
    }

    fn begin(&mut self, index: usize) {
        let (at, came) = (self.tokens[index].at, self.tokens[index].came);
        self.figures.nodes[at].3.add(self.now - came);
        self.made += 1;
        let takes = self.draft.scenario.nodes[at].time.as_ref().map_or(0, whole);
        let token = &mut self.tokens[index];
        (token.doing, token.due, token.number) = (Doing::Works, self.now + takes, self.made);
    }

    fn ends_work(&mut self, index: usize) {
        let draft = self.draft;
        let (at, case, came) = (self.tokens[index].at, self.tokens[index].case, self.tokens[index].came);
        self.tokens.swap_remove(index);
        let data = &draft.scenario.nodes[at];
        if let Some(needs) = &data.needs {
            self.free += needs.of[0].quantity;
            self.figures.clerk.1 += u64::from(needs.of[0].quantity) * data.time.as_ref().map_or(0, whole);
            self.serve();
        }
        self.leave(at, case, came);
    }

    /// The tokens that stand at a join go on as one, when each incoming flow has one.
    fn join(&mut self, at: usize, case: usize, incoming: usize) {
        let flows: Vec<usize> = (0..self.draft.model.flows.len()).filter(|f| self.draft.model.flows[*f].to.0 as usize == at).collect();
        let first_of = |tokens: &[Token], flow: usize| {
            let waits = |i: &usize| tokens[*i].doing == Doing::Joins && tokens[*i].at == at && tokens[*i].case == case && tokens[*i].via == flow;
            (0..tokens.len()).filter(waits).min_by_key(|i| tokens[*i].number)
        };
        let taken: Vec<usize> = flows.iter().filter_map(|flow| first_of(&self.tokens, *flow)).collect();
        if taken.len() < incoming {
            return;
        }
        for index in &taken {
            self.figures.nodes[at].1 += 1;
            let waited = self.now - self.tokens[*index].came;
            self.figures.nodes[at].2.add(waited);
        }
        let mut gone = taken.clone();
        gone.sort_unstable_by_key(|index| std::cmp::Reverse(*index));
        for index in gone {
            self.tokens.swap_remove(index);
        }
        self.goes(at, case);
    }

    /// The token is done at `at`, where it came at `came`, and goes on.
    fn leave(&mut self, at: usize, case: usize, came: u64) {
        self.figures.nodes[at].1 += 1;
        self.figures.nodes[at].2.add(self.now - came);
        if matches!(self.draft.model.nodes[at].kind, Kind::Activity(_)) {
            self.figures.process.3 += self.now - came;
        }
        self.goes(at, case);
    }

    /// A token for each flow that is taken out of `at`: all of a parallel gateway, else one by a draw.
    fn goes(&mut self, at: usize, case: usize) {
        let flows: Vec<usize> = (0..self.draft.model.flows.len()).filter(|f| self.draft.model.flows[*f].from.0 as usize == at).collect();
        let mut taken = flows.clone();
        if matches!(self.draft.model.nodes[at].kind, Kind::Gateway(Gateway::Exclusive)) && !flows.is_empty() {
            let set: f64 = flows.iter().filter_map(|f| self.draft.scenario.flows[*f]).sum();
            let open = flows.iter().filter(|f| self.draft.scenario.flows[**f].is_none()).count();
            let open = f64::from(u32::try_from(open).unwrap());
            let share = |f: usize| self.draft.scenario.flows[f].unwrap_or_else(|| ((1.0 - set) / open).max(0.0));
            let draw = draw(&mut self.choices[at]);
            let mut sum = 0.0;
            let chosen = flows.iter().find(|f| {
                sum += share(**f);
                sum > draw
            });
            taken = vec![*chosen.unwrap_or(flows.iter().rfind(|f| share(**f) > 0.0).unwrap_or(&flows[0]))];
        }
        for flow in &taken {
            self.figures.flows[*flow] += 1;
            let to = self.draft.model.flows[*flow].to.0 as usize;
            self.push(to, case, Doing::Comes, self.now);
            if let Some(token) = self.tokens.last_mut() {
                token.via = *flow;
            }
        }
        if taken.is_empty() {
            self.over(case);
        }
    }

    /// A case is complete when no token of it is left.
    fn over(&mut self, case: usize) {
        let left = self.tokens.iter().any(|token| token.case == case && !matches!(token.doing, Doing::Arrives { .. }));
        if !left && !self.cases[case].1 {
            self.cases[case].1 = true;
            self.figures.process.1 += 1;
            self.figures.process.2.add(self.now - self.cases[case].0);
        }
    }
}

/// The upper 53 bits of the next number, divided by 2 to the power of 53.
#[expect(clippy::cast_precision_loss, reason = "a number of 53 bits and a power of two are exact floats")]
fn draw(stream: &mut SplitMix) -> f64 {
    (stream.next() >> 11) as f64 / (1_u64 << 53) as f64
}

/// A constant time in whole minutes.
fn whole(timing: &diacraft_sim::Timing) -> u64 {
    match timing.draw {
        diacraft_sim::Distribution::Constant(minutes) => minutes.to_string().parse().unwrap(),
        _ => panic!("the second opinion takes constant times"),
    }
}

/// The crate's results in the figures of the second opinion.
fn figures(results: &Results) -> Figures {
    let minute = 60_000_000;
    let tally = |spread: &Spread| {
        let total = u64::try_from(spread.total).unwrap() / minute;
        Tally(spread.count, total, spread.least.0 / minute, spread.most.0 / minute)
    };
    let nodes = results.nodes.iter().map(|node| (node.started, node.completed, tally(&node.time), tally(&node.wait))).collect();
    let process = &results.processes[0];
    let minutes = |value: u128| u64::try_from(value).unwrap() / minute;
    let clerk = &results.resources[0];
    Figures {
        nodes,
        flows: results.flows.clone(),
        process: (process.created, process.completed, tally(&process.time), minutes(process.task_total)),
        clerk: (clerk.uses, minutes(clerk.busy), minutes(clerk.available), results.at.0 / minute),
    }
}

/// A process of `seed`: a chain of tasks, choices and splits with their joins, some of them the wrong one, and one clerk that the tasks need.
fn small(seed: u64) -> Draft {
    let mut rng = SplitMix(seed);
    let mut draft = Draft::new();
    draft.scenario.seed = seed;
    let quantity = 1 + u32::try_from(rng.below(2)).unwrap();
    let clerk = draft.resource("Clerk", quantity);
    let start = draft.start("Start", 1 + u32::try_from(rng.below(4)).unwrap());
    let number = |rng: &mut SplitMix, below: usize| f64::from(u32::try_from(rng.below(below)).unwrap());
    draft.data(start).interval = Some(minutes(number(&mut rng, 4)));
    let task = |draft: &mut Draft, rng: &mut SplitMix| {
        let time = f64::from(u32::try_from(rng.below(6)).unwrap());
        let task = draft.task("Task", time);
        if rng.below(3) > 0 {
            let units = 1 + u32::try_from(rng.below(quantity as usize)).unwrap();
            draft.needs(task, How::All, &[(clerk, units)]);
        }
        task
    };
    let mut last = start;
    for _ in 0..1 + rng.below(4) {
        if rng.below(2) == 0 {
            let next = task(&mut draft, &mut rng);
            draft.flow(last, next);
            last = next;
            continue;
        }
        let choice = rng.below(2) == 0;
        let gateway = |choice| if choice { exclusive() } else { parallel() };
        let from = draft.node("Split", gateway(choice));
        draft.flow(last, from);
        let other = if rng.below(10) == 0 { !choice } else { choice };
        let branches: Vec<NodeId> = (0..2 + rng.below(2)).map(|_| task(&mut draft, &mut rng)).collect();
        let to = draft.node("Join", gateway(other));
        for (at, branch) in branches.iter().enumerate() {
            let share = (choice && at == 0 && rng.below(2) == 0).then(|| 0.2 * f64::from(u32::try_from(rng.below(5)).unwrap()));
            draft.ruled(from, *branch, diacraft_sim::FlowRule::Always, share);
            draft.flow(*branch, to);
        }
        last = to;
    }
    let end = draft.node("End", finish());
    draft.flow(last, end);
    draft
}

#[test]
fn a_run_written_again_without_a_queue_gives_the_same_figures() {
    let (mut tokens, mut waited) = (0, 0);
    for seed in 0..300 {
        let draft = small(seed);
        let results = draft.results(Level::Resources);
        let (found, wanted) = (figures(&results), Plain::run(&draft));
        assert_eq!(found, wanted, "seed {seed}");
        tokens += found.process.0;
        waited += found.nodes.iter().map(|node| node.3.1).sum::<u64>();
    }
    assert!(tokens > 500 && waited > 100, "{tokens} {waited}");
}

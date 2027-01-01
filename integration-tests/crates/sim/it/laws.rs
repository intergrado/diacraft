//! Laws that hold for any process: 500 made at random for each (`make`), with fixed seeds, so that every run of the tests looks at the same ones.
//!
//! A run is cut after [`CAP`] events, for a made process may loop without end. The laws hold for a run that was stopped as well.

use diacraft_sim::{Cell, Ended, FlowId, Gateway, Kind, Level, Move, NodeId, ResourceId, Results, Run, Spread, Trigger, tables};
use diacraft_testkit_base::rng::SplitMix;

use crate::make::{Shape, made};
use crate::models::{Draft, finish, work};

/// The processes of each law.
const CASES: u64 = 500;

/// The most events of a run.
const CAP: u64 = 2_000;

/// Steps `run` by the numbers of `chunk`, never past the cap, and stops it there. After each step `after` sees it.
fn drive(run: &mut Run, mut chunk: impl FnMut() -> u32, mut after: impl FnMut(&Run)) {
    let mut done = 0;
    while run.progress().ended.is_none() && done < CAP {
        let most = u32::try_from(CAP - done).unwrap();
        done = run.step(chunk().clamp(1, most)).events;
        after(run);
    }
    run.stop();
}

/// The whole run of `draft`, or the run up to the cap.
fn run_of(draft: &Draft, level: Level) -> Run {
    let mut run = draft.begun(level).unwrap();
    drive(&mut run, || u32::MAX, |_| {});
    run
}

fn flows_into(draft: &Draft, node: NodeId) -> impl Iterator<Item = usize> {
    draft.model.flows.iter().enumerate().filter(move |(_, flow)| flow.to == node).map(|(at, _)| at)
}

fn flows_out_of(draft: &Draft, node: NodeId) -> Vec<usize> {
    draft.model.flows.iter().enumerate().filter(|(_, flow)| flow.from == node).map(|(at, _)| at).collect()
}

fn ids(draft: &Draft) -> impl Iterator<Item = NodeId> {
    (0..u32::try_from(draft.model.nodes.len()).unwrap()).map(NodeId)
}

/// The events on the edge of `node` that interrupt.
fn interrupting(draft: &Draft, node: NodeId) -> impl Iterator<Item = NodeId> {
    let is_one = move |kind: &Kind| matches!(kind, Kind::Boundary { on, interrupts: true, .. } if *on == node);
    ids(draft).filter(move |id| is_one(&draft.model.nodes[id.0 as usize].kind))
}

/// Whether something other than its own edge can end a token at `node`: a terminate or an error end, or an event that interrupts a sub-process
/// around it.
fn is_ended_from_outside(draft: &Draft, node: NodeId) -> bool {
    let ends = draft.model.nodes.iter().any(|node| matches!(node.kind, Kind::End(Trigger::Terminate | Trigger::Error)));
    let mut around = draft.model.nodes[node.0 as usize].parent;
    while let Some(sub) = around {
        if interrupting(draft, sub).next().is_some() {
            return true;
        }
        around = draft.model.nodes[sub.0 as usize].parent;
    }
    ends
}

/// Whether `node` begins tokens of its own: an entry of a process or of a sub-process.
fn is_entry(draft: &Draft, node: NodeId) -> bool {
    let element = &draft.model.nodes[node.0 as usize];
    let starts = draft.model.nodes.iter().any(|other| matches!(other.kind, Kind::Start(_)) && other.parent == element.parent);
    let has_no_flow = flows_into(draft, node).next().is_none();
    matches!(element.kind, Kind::Start(_)) || (element.parent.is_some() && !starts && has_no_flow)
}

fn has_content(draft: &Draft, node: NodeId) -> bool {
    draft.model.nodes.iter().any(|other| other.parent == Some(node))
}

/// The catching link that each link throws to.
fn thrown_to(draft: &Draft, node: NodeId) -> impl Iterator<Item = NodeId> {
    let throws = move |other: &NodeId| {
        let other = &draft.model.nodes[other.0 as usize];
        let element = &draft.model.nodes[node.0 as usize];
        matches!((&other.kind, &element.kind), (Kind::Throw(Trigger::Link(a)) | Kind::End(Trigger::Link(a)), Kind::Catch(Trigger::Link(b))) if a == b)
    };
    ids(draft).filter(throws)
}

/// At every moment no element has done more than it got: those that completed, those that an event on its edge took away and those that wait
/// are no more than those that started.
fn holds_at_every_moment(draft: &Draft, run: &Run, seed: u64) {
    for node in ids(draft) {
        let counts = run.counts(node);
        let taken: u64 = interrupting(draft, node).map(|edge| run.counts(edge).started).sum();
        assert!(counts.completed + taken + counts.waiting <= counts.started, "seed {seed} {node:?}: {counts:?} {taken}");
    }
}

/// Where nothing can end a token from outside and the run ended by itself, started is completed, plus interrupted, plus inside, and what went
/// out on the flows into an element came in there. Says how many elements were held so.
fn holds_at_the_end(draft: &Draft, run: &Run, results: &Results, seed: u64) -> u64 {
    let mut held = 0;
    for node in ids(draft).filter(|node| !is_ended_from_outside(draft, *node)) {
        let counts = run.counts(node);
        let taken: u64 = interrupting(draft, node).map(|edge| run.counts(edge).started).sum();
        if !has_content(draft, node) {
            assert_eq!(counts.completed + taken + counts.waiting, counts.started, "seed {seed} {node:?}");
        }
        let kind = &draft.model.nodes[node.0 as usize].kind;
        if !is_entry(draft, node) && !matches!(kind, Kind::Boundary { .. }) {
            let by_flow: u64 = flows_into(draft, node).map(|at| results.flows[at]).sum();
            let by_link: u64 = thrown_to(draft, node).map(|link| run.counts(link).completed).sum();
            assert_eq!(counts.started, by_flow + by_link, "seed {seed} {node:?} {kind:?}");
        }
        held += u64::from(counts.started > 0);
    }
    held
}

#[test]
fn no_token_is_lost_or_made_between_the_elements() {
    let mut held = 0;
    for seed in 0..CASES {
        let draft = made(seed, Shape::Any);
        let mut run = draft.begun(Level::Resources).unwrap();
        drive(&mut run, || 25, |run| holds_at_every_moment(&draft, run, seed));
        let results = run.results();
        if results.ended == Some(Ended::Done) {
            held += holds_at_the_end(&draft, &run, &results, seed);
        }
    }
    assert!(held > 1_000, "{held} elements were held to the sum");
}

/// A gateway that does not join gives out what its kind says of each token: all flows, one flow, or some flows and at least one.
#[test]
fn a_gateway_without_a_join_sends_each_token_as_its_kind_says() {
    let (mut parallel, mut inclusive, mut one) = (0_u64, 0_u64, 0_u64);
    for seed in 0..CASES {
        let draft = made(seed, Shape::Any);
        let results = run_of(&draft, Level::Resources).results();
        for node in ids(&draft) {
            let Kind::Gateway(gateway) = draft.model.nodes[node.0 as usize].kind else { continue };
            let out: Vec<u64> = flows_out_of(&draft, node).into_iter().map(|at| results.flows[at]).collect();
            let joins = matches!(gateway, Gateway::Parallel | Gateway::Inclusive) && flows_into(&draft, node).count() > 1;
            let element = &results.nodes[node.0 as usize];
            if joins || out.is_empty() {
                continue;
            }
            let (sum, done) = (out.iter().sum::<u64>(), element.completed);
            match gateway {
                Gateway::Parallel => {
                    assert!(element.started == done && out.iter().all(|each| *each == done), "seed {seed} {node:?}: {done} {out:?}");
                    parallel += u64::from(done > 0 && out.len() > 1);
                }
                Gateway::Inclusive => {
                    assert!(element.started == done && out.iter().all(|each| *each <= done) && sum >= done, "seed {seed} {node:?}: {done} {out:?}");
                    inclusive += u64::from(done > 0 && out.len() > 1);
                }
                Gateway::Exclusive | Gateway::Event => {
                    assert_eq!(sum, done, "seed {seed} {node:?}: {out:?}");
                    one += u64::from(done > 0 && out.len() > 1);
                }
            }
        }
    }
    assert!(parallel > 50 && inclusive > 50 && one > 100, "{parallel} {inclusive} {one}");
}

/// The results, the moves and the progress of a run that is stepped by the numbers of `chunk`.
fn watched(draft: &Draft, chunk: impl FnMut() -> u32) -> (Results, Vec<Move>, diacraft_sim::Progress) {
    let mut run = draft.begun(Level::Resources).unwrap();
    run.keep_moves(usize::MAX);
    let mut moves = Vec::new();
    drive(&mut run, chunk, |run| moves.extend_from_slice(run.moves()));
    (run.results(), moves, run.progress())
}

#[test]
fn the_same_data_and_seed_give_the_same_results_however_the_run_is_stepped() {
    for seed in 0..CASES {
        let draft = made(seed, Shape::Any);
        let whole = watched(&draft, || u32::MAX);
        assert_eq!(watched(&draft, || u32::MAX), whole, "seed {seed}: the same again");
        assert_eq!(watched(&draft, || 1), whole, "seed {seed}: by one");
        let mut numbers = SplitMix(seed);
        assert_eq!(watched(&draft, || u32::try_from(numbers.below(40)).unwrap()), whole, "seed {seed}: by chance");
    }
}

/// The resources are never used beyond their quantity, at no moment, and their use is within what was there.
#[test]
fn no_resource_is_ever_used_beyond_its_quantity() {
    let mut used = 0;
    for seed in 0..CASES {
        let draft = made(seed, Shape::Any);
        let mut run = draft.begun(Level::Resources).unwrap();
        drive(
            &mut run,
            || 7,
            |run| {
                for (at, resource) in draft.scenario.resources.iter().enumerate() {
                    let held = run.in_use(ResourceId(u32::try_from(at).unwrap()));
                    assert!(held <= resource.quantity, "seed {seed} {at}: {held} of {}", resource.quantity);
                }
            },
        );
        for resource in &run.results().resources {
            assert!(resource.busy <= resource.available, "seed {seed}: {resource:?}");
            assert!(resource.utilization.is_none_or(|share| (0.0..=1.0).contains(&share)), "seed {seed}: {resource:?}");
            used += u64::from(resource.busy > 0);
        }
    }
    assert!(used > 200, "{used} resources were used");
}

/// Busy is the sum over all works of units times time. A counted process tells each work by the move along the one flow out of its task.
#[test]
fn the_busy_time_of_a_resource_is_the_sum_of_its_works() {
    let (mut checked, mut work_of) = (0, 0_u128);
    for seed in 0..CASES {
        let draft = made(seed, Shape::Counted);
        let (results, moves, _) = watched(&draft, || u32::MAX);
        if results.ended != Some(Ended::Done) {
            continue;
        }
        checked += 1;
        for (at, resource) in results.resources.iter().enumerate() {
            let id = ResourceId(u32::try_from(at).unwrap());
            let added: u128 = ids(&draft).map(|node| busy_at(&draft, &moves, node, id)).sum();
            assert_eq!(resource.busy, added, "seed {seed} resource {at}");
            work_of += added;
        }
    }
    assert!(checked > 200 && work_of > 0, "{checked} {work_of}");
}

/// The units of `resource` that the works of the task `node` took, each times the time of a work: a work is over when a token leaves along the
/// flow out of the task.
fn busy_at(draft: &Draft, moves: &[Move], node: NodeId, resource: ResourceId) -> u128 {
    let data = &draft.scenario.nodes[node.0 as usize];
    let Some(needs) = &data.needs else { return 0 };
    let units: u32 = needs.of.iter().filter(|need| need.resource == resource).map(|need| need.quantity).sum();
    let Some(diacraft_sim::Timing { draw: diacraft_sim::Distribution::Constant(minutes), .. }) = &data.time else { return 0 };
    let out = flows_out_of(draft, node);
    assert!(out.len() <= 1, "a counted task has one flow out: {node:?}");
    let works = out.first().map_or(0, |flow| moves.iter().filter(|step| step.flow == FlowId(u32::try_from(*flow).unwrap())).count());
    let ticks = diacraft_sim::Ticks::of(*minutes, diacraft_sim::TimeUnit::Minute);
    u128::from(units) * u128::from(ticks.0) * u128::try_from(works).unwrap()
}

#[expect(clippy::cast_precision_loss, reason = "the sums of a small run are far below 2^53")]
fn as_float(value: u128) -> f64 {
    value as f64
}

/// Least, average and most in order, the total the average times the count, and the deviation at most half the range.
fn is_in_order(spread: &Spread, length: u64) -> bool {
    if spread.count == 0 {
        return *spread == Spread::default();
    }
    let (least, most) = (as_float(u128::from(spread.least.0)), as_float(u128::from(spread.most.0)));
    let slack = 1e-9 * most + 1e-6;
    let total = spread.average * as_float(u128::from(spread.count));
    least <= spread.average + slack
        && spread.average <= most + slack
        && (total - as_float(spread.total)).abs() <= 1e-9 * as_float(spread.total) + 1e-6
        && spread.deviation >= 0.0
        && spread.deviation <= (most - least) / 2.0 + slack
        && spread.most.0 <= length
}

/// No wait and no time is longer than the run, none is less than 0, and the figures of every spread agree.
#[test]
fn the_figures_of_waits_and_times_are_in_order() {
    let (mut waits, mut times) = (0, 0);
    for seed in 0..CASES {
        let draft = made(seed, Shape::Any);
        let results = run_of(&draft, Level::Resources).results();
        for node in &results.nodes {
            assert!(is_in_order(&node.wait, results.at.0) && is_in_order(&node.time, results.at.0), "seed {seed}: {node:?}");
            waits += u64::from(node.wait.most.0 > 0);
            times += u64::from(node.time.most.0 > 0);
        }
        for process in &results.processes {
            assert!(is_in_order(&process.time, results.at.0), "seed {seed}: {process:?}");
        }
    }
    assert!(waits > 200 && times > 1_000, "{waits} {times}");
}

/// The tokens that each element and each process completed.
fn completed(results: &Results) -> Vec<u64> {
    let nodes = results.nodes.iter().map(|node| node.completed);
    nodes.chain(results.processes.iter().map(|process| process.completed)).collect()
}

#[test]
fn a_duration_twice_as_long_never_completes_fewer_tokens() {
    let (mut compared, mut more) = (0, 0);
    for seed in 0..CASES {
        let mut draft = made(seed, Shape::Any);
        // Short enough that tokens are still under way at the end of many runs: at most four arrive, no more than five minutes apart.
        let minutes = f64::from(1 + u32::try_from(SplitMix(seed).below(20)).unwrap());
        draft.lasts(minutes);
        let short = run_of(&draft, Level::Resources).results();
        draft.lasts(2.0 * minutes);
        let long = run_of(&draft, Level::Resources).results();
        // A run that was cut at the cap has no duration to compare.
        if long.ended == Some(Ended::Stopped) || short.ended == Some(Ended::Stopped) {
            continue;
        }
        compared += 1;
        let (before, after) = (completed(&short), completed(&long));
        assert!(before.iter().zip(&after).all(|(before, after)| before <= after), "seed {seed} at {minutes}: {before:?} {after:?}");
        more += u64::from(before != after);
    }
    assert!(compared > 300 && more > 100, "{compared} {more}");
}

/// `draft` with every process, element, signal, link and resource under another name.
fn renamed(draft: &Draft) -> Draft {
    let other = |name: &str| format!("other {name}");
    let mut draft = draft.clone();
    for process in &mut draft.model.processes {
        process.name = other(&process.name);
    }
    for resource in &mut draft.scenario.resources {
        resource.name = other(&resource.name);
    }
    for node in &mut draft.model.nodes {
        node.name = other(&node.name);
        if let Kind::Start(trigger) | Kind::Catch(trigger) | Kind::Throw(trigger) | Kind::End(trigger) | Kind::Boundary { trigger, .. } =
            &mut node.kind
            && let Trigger::Signal(name) | Trigger::Link(name) = trigger
        {
            *name = other(name);
        }
    }
    draft
}

/// The cells of the tables that are no words: every number that a table holds.
fn numbers(draft: &Draft, results: &Results) -> Vec<Cell> {
    let tables = tables(&draft.model, &draft.scenario, results);
    let cells = tables.iter().flat_map(|table| table.rows.iter()).flatten();
    cells.filter(|cell| !matches!(cell, Cell::Text(_))).cloned().collect()
}

#[test]
fn renaming_everything_changes_the_names_alone() {
    for seed in 0..CASES {
        let draft = made(seed, Shape::Any);
        let other = renamed(&draft);
        let (mut first, moves, _) = watched(&draft, || u32::MAX);
        let (mut second, others, _) = watched(&other, || u32::MAX);
        assert_eq!(moves, others, "seed {seed}");
        assert_eq!(numbers(&draft, &first), numbers(&other, &second), "seed {seed}");
        let kinds = |results: &Results| results.notes.iter().map(|note| (note.at, note.kind)).collect::<Vec<_>>();
        assert_eq!(kinds(&first), kinds(&second), "seed {seed}");
        first.notes.clear();
        second.notes.clear();
        assert_eq!(first, second, "seed {seed}");
    }
}

/// `draft` with elements that no token comes to, each at the end of the model's list.
fn with_the_unreached(draft: &Draft, seed: u64) -> Draft {
    let mut other = draft.clone();
    let mut numbers = SplitMix(seed);
    for at in 0..1 + numbers.below(3) {
        let name = format!("Unreached {at}");
        match numbers.below(4) {
            // An activity without a flow gets tokens only by its own arrivals, and it has none.
            0 => {
                let task = other.node(&name, work());
                other.data(task).time = Some(crate::models::minutes(3.0));
            }
            1 => {
                other.node(&name, finish());
            }
            2 => {
                other.node(&name, crate::models::exclusive());
            }
            _ => {
                let around = other.node(&name, crate::models::sub_process());
                let inner = other.task_inside(around, "Inside", 2.0);
                other.edge(inner, Trigger::Timer, true);
            }
        }
    }
    other
}

#[test]
fn an_element_at_the_end_that_no_token_reaches_changes_no_number() {
    for seed in 0..CASES {
        let draft = made(seed, Shape::Any);
        let other = with_the_unreached(&draft, seed);
        let (first, moves, _) = watched(&draft, || u32::MAX);
        let (second, others, _) = watched(&other, || u32::MAX);
        assert_eq!(moves, others, "seed {seed}");
        assert_eq!((&second.nodes[..first.nodes.len()], &second.flows[..first.flows.len()]), (&first.nodes[..], &first.flows[..]), "seed {seed}");
        assert_eq!((&second.processes, &second.resources), (&first.processes, &first.resources), "seed {seed}");
        assert_eq!((second.at, second.ended, &second.notes), (first.at, first.ended, &first.notes), "seed {seed}");
    }
}

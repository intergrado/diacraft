//! The pools held against the plain model: made-up processes, the same ones each time, in which both must say the same at every step.

use diacraft_testkit_base::rng::SplitMix;

use super::driver::{Job, Played, Served, at, play};
use super::plain::Plain;
use crate::ids::Position;
use crate::pools::{Pools, Ticket};
use crate::test_support::{Draft, task};
use crate::{How, NodeId, ResourceId, Scenario, Ticks};

const RESOURCES: usize = 5;
const JOBS: usize = 200;

/// Asks the pools and the plain model, and asserts that they answer alike.
struct Both<'a> {
    pools: Pools,
    plain: Plain<'a>,
    scenario: &'a Scenario,
}

impl Served for Both<'_> {
    fn ask(&mut self, ticket: Ticket, node: NodeId, now: Ticks) -> bool {
        let starts = self.pools.ask(ticket, node, now);
        assert_eq!(starts, self.plain.ask(ticket, node, now));
        starts
    }

    fn give_back(&mut self, ticket: Ticket, now: Ticks, starts: &mut Vec<Ticket>) {
        self.pools.give_back(ticket, now, starts);
        assert_eq!(*starts, self.plain.leave(ticket, now));
    }

    fn leave(&mut self, ticket: Ticket, now: Ticks, starts: &mut Vec<Ticket>) {
        self.pools.leave(ticket, now, starts);
        assert_eq!(*starts, self.plain.leave(ticket, now));
    }

    fn close(&mut self) {
        self.pools.close();
        self.plain.close();
    }

    fn look(&self) {
        for (resource, it) in self.scenario.resources.iter().enumerate() {
            let in_use = self.pools.in_use(ResourceId::of(resource));
            assert_eq!(in_use, self.plain.in_use(resource));
            assert!(in_use <= it.quantity, "{in_use} of {}", it.quantity);
        }
    }
}

fn number(below: usize, rng: &mut SplitMix) -> u32 {
    u32::try_from(rng.below(below)).unwrap()
}

/// Five resources and twelve activities. With `can`, what an activity needs can be met: all of it, or one alternative at least.
fn scenario(rng: &mut SplitMix, can: bool) -> Scenario {
    let mut draft = Draft::new();
    let quantities: [u32; RESOURCES] = std::array::from_fn(|_| if can { 1 + number(4, rng) } else { number(4, rng) });
    let resources = quantities.map(|quantity| draft.resource("Someone", quantity));
    for _ in 0..12 {
        let node = draft.node("Work", task());
        let how = if rng.below(2) == 0 { How::All } else { How::Any };
        let mut left = quantities;
        let mut of = Vec::new();
        for _ in 0..rng.below(4) {
            let resource = rng.below(RESOURCES);
            let mut quantity = number(4, rng);
            if can && how == How::All {
                quantity = quantity.min(left[resource]);
                left[resource] -= quantity;
            }
            of.push((resources[resource], quantity));
        }
        if can && how == How::Any {
            // One that can always be met, somewhere in the list. Others may be of more than there is.
            let sure = resources[rng.below(RESOURCES)];
            of.retain(|(resource, _)| *resource != sure);
            of.insert(rng.below(of.len() + 1), (sure, 1));
        }
        draft.needs(node, how, &of);
    }
    draft.scenario
}

fn jobs(rng: &mut SplitMix, deadlines: bool) -> Vec<Job> {
    let mut job = || Job {
        comes: at(rng.below(400) as u64),
        node: NodeId(number(12, rng)),
        lasts: at(rng.below(20) as u64),
        deadline: deadlines.then(|| at(rng.below(60) as u64)),
    };
    (0..JOBS).map(|_| job()).collect()
}

/// Plays one made-up process and compares all that is said of it, the figures at its end included.
fn alike(scenario: &Scenario, jobs: &[Job], duration: Option<Ticks>) -> Played {
    let mut both = Both { pools: Pools::new(scenario), plain: Plain::new(scenario), scenario };
    let played = play(&mut both, jobs, duration);
    let results = both.pools.results(played.length);
    for (resource, result) in results.iter().enumerate() {
        let available = u128::from(scenario.resources[resource].quantity) * u128::from(played.length.0);
        assert_eq!((result.uses, result.busy), (both.plain.uses[resource], both.plain.busy(resource, played.length)));
        assert!(result.available == available && result.busy <= available, "{result:?}");
    }
    if duration.is_none() {
        assert!((0..RESOURCES).all(|resource| both.pools.in_use(ResourceId::of(resource)) == 0), "something is held at the end");
    }
    played
}

/// Whatever is asked for, the pools start the same work at the same time and in the same order as a walk through all who wait does.
#[test]
fn the_pools_do_what_a_walk_through_all_who_wait_does() {
    let (mut started, mut waited, mut cut_off) = (0, 0, 0);
    for seed in 0..60 {
        let mut rng = SplitMix(seed);
        let can = seed % 3 != 0;
        let (scenario, deadlines) = (scenario(&mut rng, can), !can || seed % 3 == 1);
        let jobs = jobs(&mut rng, deadlines);
        let duration = (seed % 5 == 0).then(|| at(200));
        let played = alike(&scenario, &jobs, duration);
        if can && !deadlines && duration.is_none() {
            assert_eq!(played.done, JOBS, "seed {seed}: requests that can be met block each other");
        }
        started += played.starts.len();
        waited += played.waits.iter().flatten().filter(|wait| **wait > Ticks::ZERO).count();
        cut_off += played.starts.len() - played.done;
    }
    assert!(started > 5_000 && waited > 1_000 && cut_off > 500, "{started} started, {waited} of them waited, {cut_off} were cut off");
}

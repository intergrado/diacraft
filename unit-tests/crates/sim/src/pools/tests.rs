mod driver;
mod plain;
mod property;

use super::{Pools, Ticket};
use crate::How::{All, Any};
use crate::tally::steps_of;
use crate::test_support::{Draft, task};
use crate::{How, Need, Needs, NodeId, ResourceId, ResourceResult, Scenario, Span, Ticks, TimeUnit};
use driver::{Job, at, job, play};

/// The activities of a scene, in their order.
const X: NodeId = NodeId(0);
const Y: NodeId = NodeId(1);
const Z: NodeId = NodeId(2);

/// How an activity needs what: the place and the quantity of each resource.
type Wants<'a> = (How, &'a [(u32, u32)]);

/// Resources of these quantities, and an activity for each of `wants`.
fn scene(quantities: &[u32], wants: &[Wants]) -> Scenario {
    let mut draft = Draft::new();
    for quantity in quantities {
        draft.resource("Someone", *quantity);
    }
    for (how, of) in wants {
        let node = draft.node("Work", task());
        let of: Vec<_> = of.iter().map(|(resource, quantity)| (ResourceId(*resource), *quantity)).collect();
        draft.needs(node, *how, &of);
    }
    draft.scenario
}

/// The process: tokens at 0 and 1 minute for work of 60 minutes that needs `needs` of the `quantity` there are. As, a unit costs
/// 10 each time and 0.1 a minute.
fn two_tokens(quantity: u32, needs: u32) -> (Scenario, [Job; 2]) {
    let mut scenario = scene(&[quantity], &[(All, &[(0, needs)])]);
    (scenario.resources[0].fixed_cost, scenario.resources[0].unit_cost) = (10.0, 0.1);
    (scenario, [job(0, X, 60), job(1, X, 60)])
}

/// Waits in minutes, of the jobs in their order.
fn waited(minutes: &[u64]) -> Vec<Option<Ticks>> {
    minutes.iter().map(|minutes| Some(at(*minutes))).collect()
}

/// The units taken, and the busy and the available time in minutes.
fn use_of(result: &ResourceResult) -> (u64, u128, u128) {
    let minute = u128::from(at(1).0);
    assert_eq!((result.busy % minute, result.available % minute), (0, 0));
    (result.uses, result.busy / minute, result.available / minute)
}

fn costs_of(result: &ResourceResult) -> (f64, f64, f64) {
    (result.fixed_cost, result.time_cost, result.total_cost)
}

/// The utilization in tenths of a percent, as a table shows it.
fn permille(result: &ResourceResult) -> Option<f64> {
    result.utilization.map(|share| (share * 1000.0).round())
}

/// Asks at `now` minutes and says whether the work starts.
fn ask(pools: &mut Pools, ticket: u32, node: NodeId, now: u64) -> bool {
    pools.ask(Ticket(ticket), node, at(now))
}

/// The tickets that start when the work of `ticket` ends.
fn back(pools: &mut Pools, ticket: u32, now: u64) -> Vec<u32> {
    let mut starts = Vec::new();
    pools.give_back(Ticket(ticket), at(now), &mut starts);
    starts.iter().map(|ticket| ticket.0).collect()
}

/// The tickets that start when `ticket` goes away before its work is done.
fn leave(pools: &mut Pools, ticket: u32, now: u64) -> Vec<u32> {
    let mut starts = Vec::new();
    pools.leave(Ticket(ticket), at(now), &mut starts);
    starts.iter().map(|ticket| ticket.0).collect()
}

/// How many units of each resource are in use.
fn in_use<const N: usize>(pools: &Pools) -> [u32; N] {
    std::array::from_fn(|resource| pools.in_use(ResourceId(u32::try_from(resource).unwrap())))
}

#[test]
fn work_starts_at_once_while_nobody_has_to_wait() {
    let mut draft = Draft::new();
    let clerk = draft.resource("Clerk", 2);
    draft.resource("Nobody", 0);
    let mut pools = Pools::new(&draft.scenario);
    let mut starts = Vec::new();
    assert!(pools.ask(Ticket(0), NodeId(0), Ticks::ZERO));
    pools.leave(Ticket(0), Ticks(5), &mut starts);
    pools.give_back(Ticket(0), Ticks(5), &mut starts);
    pools.close();
    assert!(starts.is_empty());
    assert_eq!((pools.in_use(clerk), pools.in_use(ResourceId(9))), (0, 0));
    let results = pools.results(Ticks(10));
    assert_eq!((results[0].available, results[0].utilization), (20, Some(0.0)));
    assert_eq!((results[1].available, results[1].utilization), (0, None));
}

#[test]
fn the_second_of_two_tokens_waits_and_each_unit_is_charged() {
    for (quantity, taken, costs) in [(1, 1, (20.0, 12.0, 32.0)), (2, 2, (40.0, 24.0, 64.0))] {
        let (scenario, jobs) = two_tokens(quantity, taken);
        let mut pools = Pools::new(&scenario);
        let played = play(&mut pools, &jobs, None);
        assert_eq!(played.starts, [(0, at(0)), (1, at(60))]);
        assert_eq!((played.waits, played.length), (waited(&[0, 59]), at(120)));
        assert_eq!(costs_of(&pools.results(at(120))[0]), costs);
    }
}

#[test]
fn the_length_of_the_run_measures_the_utilization() {
    let runs = [
        (1, None, 120, (2, 120, 120), 1000.0),
        (1, Some(240), 240, (2, 120, 240), 500.0),
        (1, Some(120), 120, (2, 120, 120), 1000.0),
        (1, Some(90), 90, (2, 90, 90), 1000.0),
        (1, Some(60), 60, (1, 60, 60), 1000.0),
        (1, Some(300), 300, (2, 120, 300), 400.0),
        (2, None, 61, (2, 120, 122), 984.0),
    ];
    for (quantity, duration, length, figures, utilization) in runs {
        let (scenario, jobs) = two_tokens(quantity, 1);
        let mut pools = Pools::new(&scenario);
        let played = play(&mut pools, &jobs, duration.map(at));
        let result = &pools.results(played.length)[0];
        assert_eq!((played.length, use_of(result), permille(result)), (at(length), figures, Some(utilization)), "{quantity}, {duration:?}");
    }
}

#[test]
fn a_token_waits_for_ever_for_what_is_not_there() {
    let (scenario, jobs) = two_tokens(0, 1);
    let mut pools = Pools::new(&scenario);
    let played = play(&mut pools, &jobs[..1], None);
    assert_eq!((played.starts.len(), played.length), (0, Ticks::ZERO));
    for length in [0, 300] {
        assert_eq!(pools.results(at(length)), [ResourceResult::default()]);
    }
}

#[test]
fn of_two_who_ask_at_one_instant_the_first_starts() {
    let scenario = scene(&[1], &[(All, &[(0, 1)])]);
    for (lasts, waits) in [([10, 20], [0, 10]), ([20, 10], [0, 20])] {
        let mut pools = Pools::new(&scenario);
        let played = play(&mut pools, &lasts.map(|lasts| job(0, X, lasts)), None);
        assert_eq!((played.waits, played.length), (waited(&waits), at(30)));
        assert_eq!(use_of(&pools.results(at(30))[0]), (2, 30, 30));
    }
}

/// A later token never overtakes, though it needs less and could start.
#[test]
fn nobody_overtakes_who_waits_for_more() {
    let scenario = scene(&[2], &[(All, &[(0, 1)]), (All, &[(0, 2)])]);
    let mut pools = Pools::new(&scenario);
    let played = play(&mut pools, &[job(0, X, 10), job(1, Y, 5), job(2, X, 1)], None);
    assert_eq!((played.waits, played.length), (waited(&[0, 9, 13]), at(16)));
    let clerk = &pools.results(at(16))[0];
    assert_eq!((use_of(clerk), permille(clerk)), ((4, 21, 32), Some(656.0)));

    let scenario = scene(&[3], &[(All, &[(0, 1)]), (All, &[(0, 3)])]);
    let mut pools = Pools::new(&scenario);
    assert!(ask(&mut pools, 0, X, 0));
    assert!(!ask(&mut pools, 1, Y, 1) && !ask(&mut pools, 2, X, 2), "two are free, but one before it needs three");
    assert_eq!(in_use(&pools), [1]);
    assert_eq!(back(&mut pools, 0, 3), [1]);
    assert_eq!(back(&mut pools, 1, 4), [2]);
}

/// Who waits for all holds nothing, and keeps its place at what is free.
#[test]
fn who_needs_all_takes_all_at_once() {
    let scenario = scene(&[1, 1], &[(All, &[(1, 1)]), (All, &[(0, 1), (1, 1)]), (All, &[(0, 1)])]);
    let mut pools = Pools::new(&scenario);
    let played = play(&mut pools, &[job(0, X, 10), job(1, Y, 5), job(2, Z, 3)], None);
    assert_eq!((played.waits, played.length), (waited(&[0, 9, 13]), at(18)));
    let results = pools.results(at(18));
    assert_eq!(results.iter().map(use_of).collect::<Vec<_>>(), [(2, 8, 18), (2, 15, 18)]);
    assert_eq!([permille(&results[0]), permille(&results[1])], [Some(444.0), Some(833.0)]);

    let mut pools = Pools::new(&scenario);
    assert!(ask(&mut pools, 0, X, 0) && !ask(&mut pools, 1, Y, 1) && !ask(&mut pools, 2, Z, 2));
    assert_eq!(in_use(&pools), [0, 1], "the one who waits for both holds nothing");
    assert_eq!(back(&mut pools, 0, 10), [1]);
    assert_eq!(in_use(&pools), [1, 1]);
    assert_eq!(back(&mut pools, 1, 15), [2]);
}

#[test]
fn who_needs_any_takes_the_first_that_is_free() {
    let mut scenario = scene(&[1, 1], &[(Any, &[(0, 1), (1, 1)])]);
    for (resource, cost) in scenario.resources.iter_mut().zip([5.0, 2.0]) {
        (resource.fixed_cost, resource.unit_cost) = (cost, 0.1);
    }
    let mut pools = Pools::new(&scenario);
    let played = play(&mut pools, &[job(0, X, 10); 3], None);
    assert_eq!((played.waits, played.length), (waited(&[0, 0, 10]), at(20)));
    let results = pools.results(at(20));
    assert_eq!((use_of(&results[0]), costs_of(&results[0])), ((2, 20, 20), (10.0, 2.0, 12.0)));
    assert_eq!((use_of(&results[1]), costs_of(&results[1])), ((1, 10, 20), (2.0, 1.0, 3.0)));

    // Three clerks can never be had, so the first two stand in the queue for the van alone, and the third gets a clerk at once.
    let scenario = scene(&[2, 1], &[(Any, &[(0, 3), (1, 1)]), (All, &[(0, 1)])]);
    let mut pools = Pools::new(&scenario);
    let played = play(&mut pools, &[job(0, X, 10), job(0, X, 10), job(1, Y, 5)], None);
    assert_eq!((played.waits, played.length), (waited(&[0, 10, 0]), at(20)));
    assert_eq!(pools.results(at(20)).iter().map(use_of).collect::<Vec<_>>(), [(1, 5, 40), (2, 20, 20)]);
}

/// Work that the end of the run cuts off is charged up to there.
#[test]
fn work_that_goes_on_at_the_end_is_charged_up_to_there() {
    let (scenario, jobs) = two_tokens(2, 2);
    let mut pools = Pools::new(&scenario);
    let played = play(&mut pools, &jobs, Some(at(90)));
    assert_eq!((played.waits, played.done), (waited(&[0, 59]), 1));
    let result = &pools.results(at(90))[0];
    assert_eq!((use_of(result), costs_of(result)), ((4, 180, 180), (40.0, 18.0, 58.0)));
}

/// A deadline of 20 minutes, first on work and then on waiting and work.
#[test]
fn a_token_that_goes_before_its_work_is_done_frees_what_it_held() {
    let scenario = scene(&[1], &[(All, &[(0, 1)])]);
    let mut pools = Pools::new(&scenario);
    let played = play(&mut pools, &[0, 5].map(|comes| Job { deadline: Some(at(20)), ..job(comes, X, 30) }), None);
    assert_eq!((played.waits, played.done, played.length), (waited(&[0, 15]), 0, at(25)));
    assert_eq!(use_of(&pools.results(at(25))[0]), (2, 25, 25));
}

/// Its second part: everything inside a sub-process ends at 10, the last to ask first.
#[test]
fn nobody_starts_when_all_go_the_last_to_ask_first() {
    let scenario = scene(&[2], &[(All, &[(0, 1)]), (All, &[(0, 2)])]);
    let mut pools = Pools::new(&scenario);
    assert!(ask(&mut pools, 0, X, 0) && !ask(&mut pools, 1, Y, 0) && !ask(&mut pools, 2, X, 0));
    for ticket in [2, 1, 0] {
        assert_eq!(leave(&mut pools, ticket, 10), [], "{ticket}");
    }
    assert_eq!(use_of(&pools.results(at(10))[0]), (1, 10, 20));
}

/// What falls on one time is done in the order it was made, so the clerk is free again when the second token of Q asks.
#[test]
fn a_unit_that_comes_back_at_an_instant_is_there_for_who_asks_after_it() {
    let scenario = scene(&[1, 1], &[(All, &[(0, 1)]), (Any, &[(0, 1), (1, 1)])]);
    let mut pools = Pools::new(&scenario);
    let played = play(&mut pools, &[job(0, X, 10), job(0, Y, 1), job(10, Y, 1)], None);
    assert_eq!((played.waits, played.length), (waited(&[0, 0, 0]), at(11)));
    assert_eq!(pools.results(at(11)).iter().map(use_of).collect::<Vec<_>>(), [(2, 11, 11), (1, 1, 11)]);
}

/// Work under way at the end of the warm-up counts from then on, and was charged before.
#[test]
fn a_warm_up_leaves_out_what_comes_before_its_end() {
    let (mut scenario, jobs) = two_tokens(1, 1);
    scenario.warm_up = Some(Span { value: 0.5, unit: TimeUnit::Hour });
    let mut pools = Pools::new(&scenario);
    play(&mut pools, &jobs, None);
    let result = &pools.results(at(120))[0];
    assert_eq!((use_of(result), permille(result), costs_of(result)), ((1, 90, 90), Some(1000.0), (10.0, 9.0, 19.0)));

    let mut scenario = scene(&[3], &[(All, &[(0, 1)])]);
    scenario.warm_up = Some(Span { value: 30.0, unit: TimeUnit::Minute });
    let mut pools = Pools::new(&scenario);
    play(&mut pools, &[job(0, X, 20), job(10, X, 30), job(30, X, 5)], None);
    let mut pools_before = Pools::new(&scenario);
    play(&mut pools_before, &[job(0, X, 20)], Some(at(25)));
    assert_eq!(pools_before.results(at(25)), [ResourceResult::default()], "a run shorter than its warm-up has no figures");
    assert_eq!(use_of(&pools.results(at(40))[0]), (1, 15, 30), "work that begins as the warm-up ends is charged");
}

/// In the person's order, and with one place in each queue.
#[test]
fn an_alternative_is_taken_in_the_order_of_the_list_or_as_the_first_to_come_free() {
    let scenario = scene(&[1, 1], &[(Any, &[(0, 1), (1, 1)]), (Any, &[(1, 1), (0, 1)]), (All, &[(0, 1)])]);
    for (node, taken) in [(X, [1, 0]), (Y, [0, 1])] {
        let mut pools = Pools::new(&scenario);
        assert!(ask(&mut pools, 0, node, 0));
        assert_eq!(in_use(&pools), taken);
        assert!(ask(&mut pools, 1, node, 0));
        assert_eq!(in_use(&pools), [1, 1], "the first is busy, so it takes the second");
    }
    for first_back in [0, 1] {
        let mut pools = Pools::new(&scenario);
        assert!(ask(&mut pools, 0, X, 0) && ask(&mut pools, 1, X, 0));
        assert!(!ask(&mut pools, 2, X, 1) && !ask(&mut pools, 3, Z, 2));
        assert_eq!(back(&mut pools, first_back, 3), [2], "whichever comes free first");
        // It stands in no queue any more: the one behind it is the next at the first resource, whoever has that now.
        let has_the_first = if first_back == 0 { 2 } else { 0 };
        assert_eq!(back(&mut pools, has_the_first, 4), [3]);
        assert_eq!(in_use(&pools), [1, 1]);
    }
}

/// One return can start several, who asked first before the others, wherever their queues stand in the list.
#[test]
fn one_return_starts_all_who_can_the_oldest_first() {
    let both: Wants = (All, &[(0, 1), (1, 1)]);
    let mut pools = Pools::new(&scene(&[2], &[(All, &[(0, 2)]), (All, &[(0, 1)])]));
    assert!(ask(&mut pools, 0, X, 0) && (1..4).all(|ticket| !ask(&mut pools, ticket, Y, 1)));
    assert_eq!(back(&mut pools, 0, 2), [1, 2]);
    assert_eq!(back(&mut pools, 2, 3), [3]);

    let mut pools = Pools::new(&scene(&[1, 1], &[both, (All, &[(0, 1)]), (All, &[(1, 1)])]));
    assert!(ask(&mut pools, 0, X, 0) && !ask(&mut pools, 1, Z, 1) && !ask(&mut pools, 2, Y, 2));
    assert_eq!(back(&mut pools, 0, 3), [1, 2]);
}

/// One who starts at an alternative leaves its other queues, and who comes to their heads can start in the same call.
#[test]
fn who_starts_makes_way_in_its_other_queues() {
    let wants: [Wants; 5] = [(All, &[(0, 1)]), (All, &[(1, 1)]), (Any, &[(0, 1), (1, 2)]), (Any, &[(1, 1), (2, 1)]), (All, &[(2, 1)])];
    let mut pools = Pools::new(&scene(&[1, 2, 1], &wants));
    assert!(ask(&mut pools, 0, NodeId(0), 0) && ask(&mut pools, 1, NodeId(1), 0) && ask(&mut pools, 2, NodeId(4), 0));
    // One unit of the second resource is free, but ticket 3 stands before it there and needs two. Ticket 5 stands behind ticket 4 at the third.
    assert!((3..6).all(|ticket| !ask(&mut pools, ticket, NodeId(ticket - 1), 1)));
    assert_eq!(in_use(&pools), [1, 1, 1]);
    assert_eq!(back(&mut pools, 0, 2), [3, 4]);
    assert_eq!(in_use(&pools), [1, 2, 1]);
    assert_eq!(back(&mut pools, 2, 3), [5]);
}

#[test]
fn who_waits_can_go_and_who_is_next_starts() {
    let mut pools = Pools::new(&scene(&[2], &[(All, &[(0, 1)]), (All, &[(0, 2)])]));
    assert!(ask(&mut pools, 0, X, 0) && !ask(&mut pools, 1, Y, 1) && !ask(&mut pools, 2, X, 2));
    assert_eq!(leave(&mut pools, 1, 3), [2], "one was free, and only the one who left stood before it");
    assert_eq!(in_use(&pools), [2]);
    assert!(!ask(&mut pools, 3, X, 4));
    assert_eq!(leave(&mut pools, 0, 5), [3], "it worked, and its unit is free");
    for gone in [0, 1, 7, u32::MAX] {
        assert_eq!((leave(&mut pools, gone, 6), back(&mut pools, gone, 6)), (vec![], vec![]), "{gone} has no request");
    }
    assert_eq!(in_use(&pools), [2]);
}

/// The run gives the ticket of a token that is gone to another one.
#[test]
fn a_ticket_used_again_does_not_wake_the_request_before() {
    let mut pools = Pools::new(&scene(&[1, 1], &[(All, &[(0, 1)]), (All, &[(1, 1)])]));
    assert!(ask(&mut pools, 0, X, 0) && ask(&mut pools, 9, Y, 0));
    assert!((1..5).all(|ticket| !ask(&mut pools, ticket, X, 1)));
    assert_eq!((leave(&mut pools, 2, 2), leave(&mut pools, 3, 2)), (vec![], vec![]));
    assert!(!ask(&mut pools, 2, Y, 3), "the ticket waits elsewhere now");
    assert!(!ask(&mut pools, 3, X, 3), "and this one at the same resource, as the last");
    assert!(!ask(&mut pools, 3, Y, 3), "a ticket has one request, and the answer to that is the same");
    assert_eq!(back(&mut pools, 0, 4), [1]);
    assert_eq!(back(&mut pools, 1, 5), [4]);
    assert_eq!(back(&mut pools, 4, 6), [3]);
    assert_eq!(back(&mut pools, 9, 7), [2]);
    assert!(ask(&mut pools, 2, X, 8), "its request goes on, and it holds nothing more");
    assert_eq!(in_use(&pools), [1, 1]);
    assert_eq!((back(&mut pools, 2, 9), back(&mut pools, 3, 9), in_use(&pools)), (vec![], vec![], [0, 0]));
}

/// All of one resource are added up, and of one that is an alternative to itself the first counts.
#[test]
fn a_resource_can_stand_twice_in_the_needs() {
    let twice: &[(u32, u32)] = &[(0, 2), (0, 1)];
    let mut pools = Pools::new(&scene(&[3], &[(All, twice), (Any, twice), (All, &[(0, 1)])]));
    assert!(ask(&mut pools, 0, X, 0));
    assert_eq!(in_use(&pools), [3]);
    back(&mut pools, 0, 1);
    assert!(ask(&mut pools, 0, Y, 2));
    assert_eq!(in_use(&pools), [2]);
    assert!(!ask(&mut pools, 1, Y, 3), "one is free, and its second alternative would do with that");
    assert_eq!(back(&mut pools, 0, 4), [1]);

    for wants in [(All, twice), (Any, &[(0, 3), (0, 1)])] {
        let mut pools = Pools::new(&scene(&[2], &[wants]));
        assert!(!ask(&mut pools, 0, X, 0), "there are never three");
    }
}

/// A quantity of 0 is no need, and without needs nobody waits and nothing is counted.
#[test]
fn a_need_of_nothing_is_none() {
    let mut pools = Pools::new(&scene(&[0, 1], &[(All, &[(0, 0), (1, 1)]), (Any, &[(0, 0), (1, 1)]), (All, &[(0, 0)]), (Any, &[])]));
    assert!(ask(&mut pools, 0, X, 0));
    assert!(!ask(&mut pools, 1, Y, 0), "the one alternative that is left is busy");
    for node in [Z, NodeId(3), NodeId(99)] {
        assert!(ask(&mut pools, 2, node, 0));
        assert_eq!((in_use(&pools), back(&mut pools, 2, 1)), ([0, 1], vec![]));
    }
    assert_eq!(back(&mut pools, 0, 2), [1]);
    assert_eq!(use_of(&pools.results(at(4))[1]), (2, 4, 4));
}

/// At the end of the run no work begins and nothing is charged for it.
#[test]
fn nobody_starts_once_the_pools_are_closed() {
    let (mut scenario, _) = two_tokens(2, 2);
    scenario.nodes.push(crate::NodeData::default());
    let mut pools = Pools::new(&scenario);
    assert!(ask(&mut pools, 0, X, 0) && !ask(&mut pools, 1, X, 1) && !ask(&mut pools, 2, X, 1));
    pools.close();
    assert_eq!(back(&mut pools, 0, 60), []);
    assert_eq!(leave(&mut pools, 1, 60), []);
    assert_eq!(in_use(&pools), [0]);
    assert!(!ask(&mut pools, 3, X, 60) && !ask(&mut pools, 4, Y, 60), "though there is enough, and one needs nothing");
    let result = &pools.results(at(60))[0];
    assert_eq!((use_of(result), costs_of(result)), ((2, 120, 120), (20.0, 12.0, 32.0)));
}

#[test]
fn results_can_be_asked_at_any_time() {
    let (scenario, _) = two_tokens(1, 1);
    let mut pools = Pools::new(&scenario);
    assert!(ask(&mut pools, 0, X, 0) && !ask(&mut pools, 1, X, 1));
    let before = pools.clone();
    for minutes in [30, 10, 30] {
        assert_eq!(use_of(&pools.results(at(minutes))[0]), (1, u128::from(minutes), u128::from(minutes)));
    }
    assert_eq!(pools, before);
    assert_eq!(back(&mut pools, 0, 60), [1]);
    assert_eq!(use_of(&pools.results(at(90))[0]), (2, 90, 90));
}

/// Below the level of resources the needs are not checked, and the pools are made of them all the same.
#[test]
fn needs_that_make_no_sense_break_nothing() {
    let mut scenario = scene(&[u32::MAX], &[(All, &[(0, u32::MAX), (0, u32::MAX)]), (All, &[(7, 1), (0, 1)]), (Any, &[(u32::MAX, 1)])]);
    scenario.nodes[2].needs = Some(Needs { how: All, of: (0..100_000).map(|at| Need { resource: ResourceId(at), quantity: 1 }).collect() });
    let steps = steps_of(|| {
        let mut pools = Pools::new(&scenario);
        assert!(ask(&mut pools, 0, X, 0), "a sum past the largest number is the largest number");
        assert!((1..3).all(|ticket| !ask(&mut pools, ticket, NodeId(ticket), 0)));
        assert_eq!(back(&mut pools, 0, u64::from(u32::MAX)), []);
        assert_eq!(in_use(&pools), [0]);
    });
    assert!(steps < 200, "{steps} steps");
}

/// The work grows with the requests and what they need, and never with the length of a queue.
#[test]
fn a_hundred_thousand_who_wait_cost_as_much_each_as_a_few() {
    const TOKENS: u32 = 100_000;
    let of_one = scene(&[1], &[(All, &[(0, 1)])]);
    let steps = steps_of(|| {
        let mut pools = Pools::new(&of_one);
        assert_eq!((0..TOKENS).filter(|ticket| ask(&mut pools, *ticket, X, 0)).count(), 1);
        for ticket in 0..TOKENS {
            assert_eq!(back(&mut pools, ticket, 1), if ticket + 1 < TOKENS { vec![ticket + 1] } else { vec![] });
        }
    });
    assert!(steps <= 5 * u64::from(TOKENS), "one after the other: {steps} steps");

    let steps = steps_of(|| {
        let mut pools = Pools::new(&of_one);
        assert_eq!((0..TOKENS).filter(|ticket| ask(&mut pools, *ticket, X, 0)).count(), 1);
        for ticket in (0..TOKENS).rev() {
            assert_eq!(leave(&mut pools, ticket, 1), []);
        }
    });
    assert!(steps <= 6 * u64::from(TOKENS), "the last to ask first: {steps} steps");

    let steps = steps_of(|| {
        let mut pools = Pools::new(&scene(&[TOKENS], &[(All, &[(0, TOKENS)]), (All, &[(0, 1)])]));
        assert!(ask(&mut pools, 0, X, 0));
        assert!((1..=TOKENS).all(|ticket| !ask(&mut pools, ticket, Y, 0)));
        assert_eq!(back(&mut pools, 0, 1).len(), TOKENS as usize);
    });
    assert!(steps <= 5 * u64::from(TOKENS), "all at once: {steps} steps");

    // The queue of the second resource stands still behind one who needs two of it. All others go through the first one, and leave the second.
    let wants: [Wants; 3] = [(All, &[(1, 1)]), (All, &[(1, 2)]), (Any, &[(0, 1), (1, 1)])];
    let steps = steps_of(|| {
        let mut pools = Pools::new(&scene(&[1, 2], &wants));
        assert!(ask(&mut pools, 0, X, 0) && !ask(&mut pools, 1, Y, 0) && ask(&mut pools, 2, Z, 0));
        for turn in 0..TOKENS {
            let (works, waits) = (2 + turn % 2, 3 - turn % 2);
            assert!(!ask(&mut pools, waits, Z, 1));
            assert_eq!(back(&mut pools, works, 1), [waits]);
        }
    });
    assert!(steps <= 12 * u64::from(TOKENS), "past a queue that stands still: {steps} steps");
}

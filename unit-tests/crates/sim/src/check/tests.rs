//! One test for each thing a check can say, with its weight, its place and its words, and that a level that does not read the value says nothing.

use super::checked;
use crate::ids::Position;
use crate::tally::steps_of;
use crate::test_support::{Draft, minutes, sub_process, task};
use crate::{
    Activity, Distribution, Finding, FindingKind, FlowId, FlowRule, Gateway, How, Input, Kind, Level, Model, Need, Needs, NodeId, Place, RefusalKind,
    ResourceId, Scenario, Span, TimeUnit, Timing, Trigger, Unsupported, Weight, check,
};

/// A value outside its range, the first level that looks at it, and what the check says.
const BROKEN: [Broken; 22] = [
    (
        Input::Duration,
        |d| d.scenario.duration = span(0.0, TimeUnit::Day),
        Place::Model,
        Level::Time,
        "The duration is not valid. It must be above zero.",
    ),
    (Input::Duration, |d| d.scenario.duration = span(-1.0, TimeUnit::Day), Place::Model, Level::Time, "The duration is not valid. It is below zero."),
    (
        Input::Duration,
        |d| d.scenario.duration = span(36_501.0, TimeUnit::Day),
        Place::Model,
        Level::Time,
        "The duration is not valid. It is longer than 36,500 days.",
    ),
    (Input::WarmUp, |d| d.scenario.warm_up = span(-1.0, TimeUnit::Day), Place::Model, Level::Time, "The warm-up is not valid. It is below zero."),
    (
        Input::WarmUp,
        |d| d.scenario.warm_up = span(f64::NAN, TimeUnit::Day),
        Place::Model,
        Level::Time,
        "The warm-up is not valid. One of its values is not a number.",
    ),
    (
        Input::Arrivals,
        |d| d.data(NodeId(0)).arrivals = Some(1_000_000_001),
        Place::Node(NodeId(0)),
        Level::Validation,
        "The number of arrivals of Order received is not valid. Arrivals are a whole number from 0 to 1,000,000,000.",
    ),
    (
        Input::Interval,
        |d| d.data(NodeId(0)).interval = Some(uniform(2.0, 1.0)),
        Place::Node(NodeId(0)),
        Level::Time,
        "The arrival interval of Order received is not valid. The lowest value is above the highest.",
    ),
    (
        Input::Time,
        |d| d.data(NodeId(1)).time = Some(uniform(2.0, 1.0)),
        Place::Node(NodeId(1)),
        Level::Time,
        "The processing time of Check is not valid. The lowest value is above the highest.",
    ),
    (
        Input::Time,
        |d| d.data(NodeId(1)).time = Some(Timing { draw: Distribution::Constant(100.1), unit: TimeUnit::Year }),
        Place::Node(NodeId(1)),
        Level::Time,
        "The processing time of Check is not valid. It is longer than 36,500 days.",
    ),
    (
        Input::Time,
        |d| d.data(NodeId(3)).time = Some(minutes(-1.0)),
        Place::Node(NodeId(3)),
        Level::Time,
        "The time until Late happens is not valid. It is below zero.",
    ),
    (
        Input::Probability,
        |d| d.data(NodeId(3)).probability = Some(1.1),
        Place::Node(NodeId(3)),
        Level::Validation,
        "The probability of Late is not valid. A probability is from 0 to 1.",
    ),
    (
        Input::Probability,
        |d| d.scenario.flows[3] = Some(-0.1),
        Place::Flow(FlowId(3)),
        Level::Validation,
        "The probability of the flow from Paid? to Done is not valid. A probability is from 0 to 1.",
    ),
    (
        Input::Probability,
        |d| d.scenario.flows[4] = Some(f64::NAN),
        Place::Flow(FlowId(4)),
        Level::Validation,
        "The probability of the flow from Paid? to Check is not valid. A probability is from 0 to 1.",
    ),
    (
        Input::Needs,
        |d| d.needs(NodeId(1), How::Any, &[(ResourceId(0), 1); 33]),
        Place::Node(NodeId(1)),
        Level::Resources,
        "The list of resources of Check is not valid. An activity names up to 32 resources, and it names 33.",
    ),
    (
        Input::Needs,
        |d| d.needs(NodeId(1), How::All, &[(ResourceId(0), 1_000_001)]),
        Place::Node(NodeId(1)),
        Level::Resources,
        "The quantity of Clerk that Check needs is not valid. A quantity is a whole number from 0 to 1,000,000.",
    ),
    (
        Input::FixedCost,
        |d| d.data(NodeId(1)).fixed_cost = Some(-1.0),
        Place::Node(NodeId(1)),
        Level::Resources,
        "The fixed cost of Check is not valid. A cost is from 0 to 1,000,000,000,000,000.",
    ),
    (
        Input::FixedCost,
        |d| d.data(NodeId(1)).fixed_cost = Some(1.1e15),
        Place::Node(NodeId(1)),
        Level::Resources,
        "The fixed cost of Check is not valid. A cost is from 0 to 1,000,000,000,000,000.",
    ),
    (
        Input::Quantity,
        |d| d.scenario.resources[0].quantity = 1_000_001,
        Place::Resource(ResourceId(0)),
        Level::Resources,
        "The quantity of Clerk is not valid. A quantity is a whole number from 0 to 1,000,000.",
    ),
    (
        Input::FixedCost,
        |d| d.scenario.resources[0].fixed_cost = f64::INFINITY,
        Place::Resource(ResourceId(0)),
        Level::Resources,
        "The fixed cost of Clerk is not valid. A cost is from 0 to 1,000,000,000,000,000.",
    ),
    (
        Input::UnitCost,
        |d| d.scenario.resources[0].unit_cost = f64::NAN,
        Place::Resource(ResourceId(0)),
        Level::Resources,
        "The cost per time unit of Clerk is not valid. A cost is from 0 to 1,000,000,000,000,000.",
    ),
    (
        Input::Time,
        |d| d.data(NodeId(1)).time = Some(minutes(f64::INFINITY)),
        Place::Node(NodeId(1)),
        Level::Time,
        "The processing time of Check is not valid. One of its values is not a number.",
    ),
    (
        Input::Time,
        |d| d.data(NodeId(1)).time = Some(Timing { draw: Distribution::Binomial { trials: 1, probability: 2.0 }, unit: TimeUnit::Day }),
        Place::Node(NodeId(1)),
        Level::Time,
        "The processing time of Check is not valid. A probability is from 0 to 1.",
    ),
];

const LEVELS: [Level; 3] = [Level::Validation, Level::Time, Level::Resources];

/// One value that is not valid: how to set it, where it stands, the first level that reads it, and its words.
type Broken = (Input, fn(&mut Draft), Place, Level, &'static str);

/// The findings of `kind` at `level`.
fn of_kind(draft: &Draft, level: Level, kind: FindingKind) -> Vec<Finding> {
    draft.findings(level).into_iter().filter(|finding| finding.kind == kind).collect()
}

/// Asserts that `kind` is found once at each level from `from` on, with this weight, place and words, and never at a level before it.
fn found_from(draft: &Draft, from: Level, kind: FindingKind, weight: Weight, at: Place, words: &str) {
    for level in LEVELS {
        let found = of_kind(draft, level, kind);
        let wanted = Finding { weight, at, kind, words: words.to_owned() };
        assert_eq!(found, if level < from { vec![] } else { vec![wanted] }, "{level:?}");
    }
}

/// Asserts that no level finds anything of `kind`.
fn never_found(draft: &Draft, kind: FindingKind) {
    for level in LEVELS {
        assert_eq!(of_kind(draft, level, kind), [], "{level:?}");
    }
}

fn on(on: NodeId, trigger: Trigger) -> Kind {
    Kind::Boundary { on, trigger, interrupts: true }
}

fn link(name: &str) -> Trigger {
    Trigger::Link(name.to_owned())
}

fn signal(name: &str) -> Trigger {
    Trigger::Signal(name.to_owned())
}

fn uniform(min: f64, max: f64) -> Timing {
    Timing { draw: Distribution::Uniform { min, max }, unit: TimeUnit::Minute }
}

fn normal(mean: f64, deviation: f64) -> Timing {
    Timing { draw: Distribution::Normal { mean, deviation }, unit: TimeUnit::Minute }
}

fn span(value: f64, unit: TimeUnit) -> Option<Span> {
    Some(Span { value, unit })
}

#[test]
fn a_sound_process_has_nothing_to_find() {
    let (mut draft, _, check, _) = Draft::sound();
    let clerk = draft.resource("Clerk", 1);
    draft.needs(check, How::All, &[(clerk, 1)]);
    for level in LEVELS {
        assert_eq!(draft.findings(level), [], "{level:?}");
    }
}

// ---- what stops a run ----

#[test]
fn a_process_without_a_start_is_told_once_and_nothing_else_of_its_ways() {
    let mut draft = Draft::new();
    let wait = draft.node("Wait", Kind::Catch(Trigger::Timer));
    let end = draft.node("Done", Kind::End(Trigger::None));
    draft.flow(wait, end);
    found_from(&draft, Level::Validation, FindingKind::NoStart, Weight::Stops, Place::Model, "The process has no start event.");
    assert_eq!(draft.findings(Level::Validation).len(), 1);
    assert_eq!(of_kind(&Draft::new(), Level::Validation, FindingKind::NoStart).len(), 1);
}

#[test]
fn each_kind_that_does_not_run_is_named() {
    let kinds = [
        (Unsupported::MultipleEvent, "an event with several triggers"),
        (Unsupported::ComplexGateway, "a complex gateway"),
        (Unsupported::StartingGateway, "an event-based gateway that starts a process"),
        (Unsupported::SeveralInstances, "an activity with several instances"),
        (Unsupported::Transaction, "a transaction"),
        (Unsupported::AdHoc, "an ad hoc sub-process"),
        (Unsupported::EventSubProcess, "an event sub-process"),
        (Unsupported::Conversation, "a conversation"),
    ];
    for (kind, words) in kinds {
        let (mut draft, ..) = Draft::sound();
        let it = draft.node("Ship", Kind::Unsupported(kind));
        let words = format!("Ship is {words}. The simulation cannot run it.");
        found_from(&draft, Level::Validation, FindingKind::Unsupported(kind), Weight::Stops, Place::Node(it), &words);
        // That no way leads to it is no news beside that.
        never_found(&draft, FindingKind::NotReached);
    }
    let (mut draft, ..) = Draft::sound();
    draft.node(" ", Kind::Unsupported(Unsupported::AdHoc));
    assert_eq!(draft.findings(Level::Validation)[0].words, "An element without a name is an ad hoc sub-process. The simulation cannot run it.");
}

/// An event of another trigger is a condition there.
#[test]
fn only_what_waits_may_follow_an_event_based_gateway() {
    let (mut draft, _, check, _) = Draft::sound();
    let gateway = draft.node("Answer?", Kind::Gateway(Gateway::Event));
    draft.flow(check, gateway);
    let waits = [
        Kind::Catch(Trigger::Message),
        Kind::Catch(signal("late")),
        Kind::Catch(Trigger::Timer),
        Kind::Catch(Trigger::Other),
        Kind::Activity(Activity { receives: true, repeats: false }),
    ];
    for kind in waits {
        let next = draft.node("Next", kind);
        draft.flow(gateway, next);
    }
    never_found(&draft, FindingKind::AfterEventGateway);
    let kinds = [
        task(),
        sub_process(),
        Kind::Catch(Trigger::None),
        Kind::Catch(link("2")),
        Kind::Catch(Trigger::Error),
        Kind::Throw(Trigger::Message),
        Kind::Gateway(Gateway::Exclusive),
    ];
    for kind in kinds {
        let mut draft = draft.clone();
        let next = draft.node("Pay", kind);
        draft.flow(gateway, next);
        draft.flow(gateway, next);
        let words = "Pay follows the event-based gateway Answer?. Only a message, a signal, a timer, a condition or a receive task can follow it.";
        found_from(&draft, Level::Validation, FindingKind::AfterEventGateway, Weight::Stops, Place::Node(next), words);
        draft.model.nodes[gateway.at()].name.clear();
        let words = &of_kind(&draft, Level::Validation, FindingKind::AfterEventGateway)[0].words;
        assert!(words.starts_with("Pay follows an event-based gateway without a name. Only"), "{words}");
    }
}

#[test]
fn a_thrown_link_needs_one_event_that_catches_it() {
    let (mut draft, _, check, _) = Draft::sound();
    let jump = draft.node("To page 2", Kind::Throw(link("2")));
    draft.flow(check, jump);
    found_from(&draft, Level::Validation, FindingKind::LinkNotCaught, Weight::Stops, Place::Node(jump), "No link event catches To page 2.");
    draft.node("From page 1", Kind::Catch(link("2")));
    never_found(&draft, FindingKind::LinkNotCaught);
    never_found(&draft, FindingKind::NotReached);
    draft.node("From page 1", Kind::Catch(link("2")));
    found_from(&draft, Level::Validation, FindingKind::LinkCaughtTwice, Weight::Stops, Place::Node(jump), "Two link events catch To page 2.");
    draft.node("From page 1", Kind::Catch(link("2")));
    found_from(&draft, Level::Validation, FindingKind::LinkCaughtTwice, Weight::Stops, Place::Node(jump), "3 link events catch To page 2.");
}

#[test]
fn the_probabilities_after_a_gateway_that_chooses_one_flow_add_up() {
    let after = |gateway: Gateway, shares: &[Option<f64>]| {
        let (mut draft, _, check, end) = Draft::sound();
        let choice = draft.node("Paid?", Kind::Gateway(gateway));
        draft.flow(check, choice);
        for share in shares {
            draft.share(choice, end, *share);
        }
        (draft, choice)
    };
    for gateway in [Gateway::Exclusive, Gateway::Event] {
        for (shares, sum) in [(&[Some(0.7), Some(0.5)][..], "120 %"), (&[Some(0.7), Some(0.5), None], "120 %"), (&[Some(0.5), Some(0.4)], "90 %")] {
            let (draft, choice) = after(gateway, shares);
            let words = format!("The probabilities after Paid? add up to {sum}. They must add up to 100 %.");
            found_from(&draft, Level::Validation, FindingKind::Probabilities, Weight::Stops, Place::Node(choice), &words);
        }
        for shares in [&[Some(0.7), Some(0.3)][..], &[Some(0.1); 10], &[Some(0.5), Some(0.4), None], &[None, None], &[Some(1.0 + 1e-10), None], &[]] {
            never_found(&after(gateway, shares).0, FindingKind::Probabilities);
        }
        // A probability that is none has a finding of its own.
        never_found(&after(gateway, &[Some(f64::NAN), Some(0.5)]).0, FindingKind::Probabilities);
    }
    for gateway in [Gateway::Inclusive, Gateway::Parallel] {
        never_found(&after(gateway, &[Some(0.7), Some(0.5)]).0, FindingKind::Probabilities);
    }
}

/// Of the events that interrupt, those that go by their probability make no more than 100 %. The first level reads no time.
#[test]
fn the_probabilities_of_the_events_on_an_edge_add_up_to_no_more_than_100_percent() {
    let with = |events: &[(Trigger, bool, f64)]| {
        let (mut draft, _, check, _) = Draft::sound();
        for (trigger, interrupts, share) in events {
            let edge = draft.node("Edge", Kind::Boundary { on: check, trigger: trigger.clone(), interrupts: *interrupts });
            draft.data(edge).probability = Some(*share);
        }
        (draft, check)
    };
    let (mut draft, check) = with(&[(Trigger::Error, true, 0.7), (Trigger::Other, true, 0.5), (Trigger::Other, false, 0.9)]);
    let (at, kind) = (Place::Node(check), FindingKind::EdgeProbabilities);
    let words = "The probabilities of the events on Check add up to 120 %.";
    found_from(&draft, Level::Validation, kind, Weight::Stops, at, words);
    // One that has a time goes by that, where the level reads it.
    draft.data(NodeId(3)).time = Some(minutes(1.0));
    assert_eq!(of_kind(&draft, Level::Validation, kind).len(), 1);
    assert_eq!((of_kind(&draft, Level::Time, kind), of_kind(&draft, Level::Resources, kind)), (vec![], vec![]));
    // One that somebody sends to goes by that.
    draft.data(NodeId(3)).time = None;
    draft.message(NodeId(0), NodeId(3));
    never_found(&draft, kind);
    for shares in [&[0.7, 0.3][..], &[0.1; 10], &[1.0], &[1.0, 1e-10], &[0.7, f64::NAN]] {
        let events: Vec<_> = shares.iter().map(|share| (Trigger::Other, true, *share)).collect();
        never_found(&with(&events).0, kind);
    }
}

#[test]
fn a_process_that_no_token_comes_to_does_not_run() {
    let words = "No token arrives. Give a start event its arrivals.";
    let (mut draft, start, ..) = Draft::sound();
    draft.data(start).arrivals = Some(0);
    found_from(&draft, Level::Validation, FindingKind::NoArrivals, Weight::Stops, Place::Model, words);
    never_found(&draft, FindingKind::NoTokens);
    // An interval counts from the level of times on.
    draft.data(start).arrivals = None;
    draft.data(start).interval = Some(minutes(5.0));
    draft.scenario.duration = span(1.0, TimeUnit::Hour);
    assert_eq!(of_kind(&draft, Level::Validation, FindingKind::NoArrivals).len(), 1);
    assert_eq!(of_kind(&draft, Level::Time, FindingKind::NoArrivals), []);
}

#[test]
fn a_start_that_never_stops_needs_a_number_of_arrivals_or_a_duration() {
    let words = "Order received never stops. Give it a number of arrivals, or give the scenario a duration.";
    let (mut draft, start, ..) = Draft::sound();
    draft.data(start).arrivals = None;
    draft.data(start).interval = Some(minutes(5.0));
    found_from(&draft, Level::Time, FindingKind::NeverStops, Weight::Stops, Place::Node(start), words);
    draft.scenario.duration = span(12.0, TimeUnit::Minute);
    never_found(&draft, FindingKind::NeverStops);
    draft.data(start).interval = Some(uniform(-3.0, 0.0));
    found_from(&draft, Level::Time, FindingKind::NeverStops, Weight::Stops, Place::Node(start), words);
    draft.data(start).arrivals = Some(3);
    never_found(&draft, FindingKind::NeverStops);
}

/// The first level reads neither the duration nor the warm-up.
#[test]
fn a_warm_up_ends_before_the_run() {
    let (mut draft, ..) = Draft::sound();
    draft.scenario.duration = span(1.0, TimeUnit::Hour);
    for minutes in [60.0, 61.0] {
        draft.scenario.warm_up = span(minutes, TimeUnit::Minute);
        found_from(&draft, Level::Time, FindingKind::LongWarmUp, Weight::Stops, Place::Model, "The warm-up is as long as the run.");
    }
    draft.scenario.warm_up = span(59.0, TimeUnit::Minute);
    never_found(&draft, FindingKind::LongWarmUp);
    draft.scenario.warm_up = span(1.0, TimeUnit::Year);
    draft.scenario.duration = None;
    never_found(&draft, FindingKind::LongWarmUp);
}

/// The process of the cases: `Order received` (0), `Check` (1) with the event `Late` (3) on its edge, `Paid?` (4), `Done` (2).
fn full() -> Draft {
    let (mut draft, _, check, end) = Draft::sound();
    let late = draft.node("Late", on(check, Trigger::Other));
    let choice = draft.node("Paid?", Kind::Gateway(Gateway::Exclusive));
    draft.data(late).probability = Some(0.1);
    draft.flow(late, choice);
    draft.share(choice, end, Some(0.25));
    draft.share(choice, check, None);
    let clerk = draft.resource("Clerk", 5);
    draft.needs(check, How::All, &[(clerk, 1)]);
    draft
}

#[test]
fn a_value_outside_its_range_is_told_with_its_reason() {
    assert_eq!(full().findings(Level::Resources), []);
    for (input, spoil, at, from, words) in BROKEN {
        let mut draft = full();
        spoil(&mut draft);
        found_from(&draft, from, FindingKind::NotValid(input), Weight::Stops, at, words);
    }
}

/// A value at its limit is taken.
#[test]
fn a_value_at_its_limit_is_valid() {
    let mut draft = full();
    draft.scenario.duration = span(36_500.0, TimeUnit::Day);
    draft.scenario.warm_up = span(0.0, TimeUnit::Day);
    draft.data(NodeId(0)).arrivals = Some(1_000_000_000);
    draft.data(NodeId(1)).time = Some(Timing { draw: Distribution::Constant(100.0), unit: TimeUnit::Year });
    draft.data(NodeId(1)).fixed_cost = Some(1e15);
    draft.data(NodeId(3)).probability = Some(1.0);
    draft.scenario.flows[3] = Some(1.0);
    draft.scenario.resources[0].quantity = 1_000_000;
    draft.scenario.resources[0].unit_cost = 1e15;
    let mut of = vec![Need { resource: ResourceId(0), quantity: 0 }; 31];
    of.push(Need { resource: ResourceId(0), quantity: 1_000_000 });
    draft.data(NodeId(1)).needs = Some(Needs { how: How::All, of });
    assert_eq!(draft.findings(Level::Resources), []);
}

/// A value stays on an element that no longer takes it, and a run passes it over.
#[test]
fn a_value_on_an_element_that_takes_none_is_passed_over() {
    let (mut draft, start, check, end) = Draft::sound();
    let split = draft.node("Split", Kind::Gateway(Gateway::Parallel));
    let pay = draft.node("Pay", sub_process());
    let inner = draft.inside(pay, "Begin", Kind::Start(Trigger::None));
    let clerk = draft.resource("Clerk", 1);
    draft.flow(check, split);
    draft.flow(split, pay);
    draft.share(split, end, Some(9.0));
    draft.scenario.flows[0] = Some(9.0);
    for (node, everything) in [(start, false), (check, false), (end, true), (split, true), (pay, true), (inner, true)] {
        let data = draft.data(node);
        data.probability = Some(9.0);
        if everything {
            data.arrivals = Some(u32::MAX);
            data.interval = Some(normal(0.0, 1.0));
            data.time = Some(minutes(-1.0));
            data.needs = Some(Needs { how: How::All, of: vec![Need { resource: clerk, quantity: u32::MAX }; 40] });
        }
    }
    draft.data(end).fixed_cost = Some(-1.0);
    draft.data(start).time = Some(minutes(-1.0));
    for level in LEVELS {
        assert_eq!(draft.findings(level), [], "{level:?}");
    }
}

// ---- what is missing ----

#[test]
fn a_start_without_tokens_beside_one_that_has_some_is_told() {
    let (mut draft, start, check, _) = Draft::sound();
    let post = draft.node("Letter received", Kind::Start(Trigger::Message));
    draft.flow(post, check);
    let words = "Letter received gets no tokens. Give it a number of arrivals.";
    found_from(&draft, Level::Validation, FindingKind::NoTokens, Weight::Missing, Place::Node(post), words);
    // An activity that nothing leads to is a start too.
    draft.model.nodes[post.at()].kind = task();
    assert_eq!(of_kind(&draft, Level::Validation, FindingKind::NoTokens).len(), 1);
    // A message from the model brings its tokens.
    let mut told = draft.clone();
    told.message(start, post);
    never_found(&told, FindingKind::NoTokens);
    // An interval counts from the level of times on.
    draft.data(post).interval = Some(minutes(1.0));
    draft.scenario.duration = span(1.0, TimeUnit::Day);
    assert_eq!(of_kind(&draft, Level::Validation, FindingKind::NoTokens).len(), 1);
    assert_eq!(of_kind(&draft, Level::Time, FindingKind::NoTokens), []);
}

#[test]
fn an_activity_without_a_time_is_told_from_the_level_of_times_on() {
    let (mut draft, _, check, end) = Draft::sound();
    let pay = draft.node("Pay", sub_process());
    draft.flow(check, pay);
    draft.flow(pay, end);
    let words = "Pay has no processing time. It takes none.";
    found_from(&draft, Level::Time, FindingKind::NoTime, Weight::Missing, Place::Node(pay), words);
    // With content the time is that of the activities inside.
    let book = draft.inside(pay, "", task());
    let words = "An activity without a name has no processing time. It takes none.";
    found_from(&draft, Level::Time, FindingKind::NoTime, Weight::Missing, Place::Node(book), words);
}

#[test]
fn a_process_without_resources_is_told_at_the_level_of_resources() {
    let (draft, ..) = Draft::sound();
    found_from(&draft, Level::Resources, FindingKind::NoResources, Weight::Missing, Place::Model, "The process has no resources.");
}

// ---- what a person should know ----

/// The trigger does not matter, and the first level reads no time.
#[test]
fn an_event_on_an_edge_that_nothing_makes_happen_is_told() {
    let with = |trigger: Trigger| {
        let (mut draft, _, check, _) = Draft::sound();
        let edge = draft.node("Cancelled", on(check, trigger));
        (draft, edge)
    };
    let told = |draft: &Draft, at: NodeId, words: [&[&str]; 3]| {
        for (level, words) in LEVELS.into_iter().zip(words) {
            let (weight, at, kind) = (Weight::Warns, Place::Node(at), FindingKind::NeverHappens);
            let wanted: Vec<Finding> = words.iter().map(|words| Finding { weight, at, kind, words: (*words).to_owned() }).collect();
            assert_eq!(of_kind(draft, level, kind), wanted, "{level:?}: {:?}", draft.model.nodes.last());
        }
    };
    let first = &["Cancelled has no probability. It never happens."][..];
    let later = &["Cancelled has no time and no probability. It never happens."][..];
    for trigger in [Trigger::None, Trigger::Message, Trigger::Timer, signal("stop"), Trigger::Error, Trigger::Other] {
        let (draft, edge) = with(trigger);
        told(&draft, edge, [first, later, later]);
        let mut timed = draft.clone();
        timed.data(edge).time = Some(minutes(20.0));
        told(&timed, edge, [first, &[], &[]]);
        for share in [0.0, 1.0] {
            let mut likely = draft.clone();
            likely.data(edge).probability = Some(share);
            never_found(&likely, FindingKind::NeverHappens);
        }
        let mut sent = draft.clone();
        sent.message(NodeId(0), edge);
        never_found(&sent, FindingKind::NeverHappens);
    }
    let (mut draft, _) = with(signal("stop"));
    draft.node("Stop", Kind::End(signal("stop")));
    never_found(&draft, FindingKind::NeverHappens);
}

/// A message event among message flows, and a signal event among thrown signals.
#[test]
fn an_event_that_waits_for_what_nobody_sends_is_told_where_others_send() {
    for (trigger, other) in [(Trigger::Message, Trigger::Message), (signal("paid"), signal("late"))] {
        let (mut draft, start, check, end) = Draft::sound();
        let wait = draft.node("Paid", Kind::Catch(trigger));
        draft.flow(check, wait);
        // Alone it is an event with a time.
        never_found(&draft, FindingKind::NoSender);
        let throw = draft.node("Tell", Kind::Throw(other.clone()));
        draft.flow(start, throw);
        if other == Trigger::Message {
            draft.message(wait, wait);
            never_found(&draft, FindingKind::NoSender);
            draft.message(throw, end);
        }
        let words = "No one sends the message that Paid waits for. It passes after its time.";
        found_from(&draft, Level::Validation, FindingKind::NoSender, Weight::Warns, Place::Node(wait), words);
        draft.message(throw, wait);
        never_found(&draft, FindingKind::NoSender);
    }
    // Neither do signals make a message event stand out, nor is an event that waits for nothing of the kind told.
    let (mut draft, start, check, end) = Draft::sound();
    let (wait, timer) = (draft.node("Paid", Kind::Catch(signal("paid"))), draft.node("Late", Kind::Catch(Trigger::Timer)));
    draft.flow(check, wait);
    draft.flow(check, timer);
    draft.message(start, end);
    never_found(&draft, FindingKind::NoSender);
}

/// An error goes to the nearest sub-process around it that has an event for it.
#[test]
fn an_error_inside_makes_the_error_event_on_the_edge_happen() {
    let (mut draft, _, check, end) = Draft::sound();
    let [outer, inner] = ["Outer", "Inner"].map(|name| (name, sub_process()));
    let outer = draft.node(outer.0, outer.1);
    let inner = draft.inside(outer, inner.0, inner.1);
    draft.flow(check, outer);
    draft.flow(outer, end);
    draft.inside(inner, "Failed", Kind::End(Trigger::Error));
    let far = draft.node("Far", on(outer, Trigger::Error));
    let words =
        |draft: &Draft| of_kind(draft, Level::Validation, FindingKind::NeverHappens).into_iter().map(|finding| finding.at).collect::<Vec<_>>();
    assert_eq!(words(&draft), []);
    draft.inside(outer, "Near", on(inner, Trigger::Error));
    assert_eq!(words(&draft), [Place::Node(far)]);
}

/// It runs, and the token waits.
#[test]
fn work_that_needs_more_than_there_is_is_told() {
    let setup = |how: How, of: &[(usize, u32)]| {
        let (mut draft, _, check, _) = Draft::sound();
        let resources = [("Clerk", 2), ("Boss", 1), ("Robot", 0)].map(|(name, quantity)| draft.resource(name, quantity));
        let of: Vec<_> = of.iter().map(|(resource, quantity)| (resources[*resource], *quantity)).collect();
        draft.needs(check, how, &of);
        draft
    };
    let words = |how: How, of: &[(usize, u32)]| -> Vec<String> {
        of_kind(&setup(how, of), Level::Resources, FindingKind::TooFew).into_iter().map(|finding| finding.words).collect()
    };
    let clerks = "Check needs 3 of Clerk, and there are 2. Its tokens wait for ever.";
    let draft = setup(How::All, &[(0, 3), (1, 1)]);
    found_from(&draft, Level::Resources, FindingKind::TooFew, Weight::Warns, Place::Node(NodeId(1)), clerks);
    let bosses = "Check needs 2 of Boss, and there is 1. Its tokens wait for ever.";
    let robots = "Check needs 1 of Robot, and there is none. Its tokens wait for ever.";
    assert_eq!(words(How::All, &[(0, 2), (1, 2), (2, 1)]), [bosses, robots]);
    assert_eq!(words(How::All, &[(0, 2), (1, 1), (2, 0)]), [] as [&str; 0]);
    // Twice the same resource is needed twice.
    assert_eq!(words(How::All, &[(0, 2), (0, 1)]), [clerks]);
    // Of alternatives, one that there is enough of will do.
    assert_eq!(words(How::Any, &[(0, 3), (1, 1)]), [] as [&str; 0]);
    assert_eq!(words(How::Any, &[(0, 3), (2, 1), (1, 2)]), [clerks]);
    assert_eq!(words(How::Any, &[(0, 0)]), [] as [&str; 0]);
}

#[test]
fn a_normal_distribution_that_often_draws_no_time_is_told() {
    let (mut draft, start, check, end) = Draft::sound();
    draft.data(check).time = Some(normal(5.0, 2.0));
    let words = "The time of Check often comes out below zero. Such a time counts as 0.";
    found_from(&draft, Level::Time, FindingKind::OftenNegative, Weight::Warns, Place::Node(check), words);
    draft.data(check).time = Some(normal(6.0, 2.0));
    never_found(&draft, FindingKind::OftenNegative);
    draft.data(start).interval = Some(normal(5.0, 2.0));
    let words = "The arrival interval of Order received often comes out below zero. Such a time counts as 0.";
    found_from(&draft, Level::Time, FindingKind::OftenNegative, Weight::Warns, Place::Node(start), words);
    draft.data(start).interval = None;
    let wait = draft.node("Wait", Kind::Catch(Trigger::Timer));
    draft.flow(wait, end);
    draft.data(wait).time = Some(normal(0.0, 1.0));
    let words = "The time of Wait often comes out below zero. Such a time counts as 0.";
    found_from(&draft, Level::Time, FindingKind::OftenNegative, Weight::Warns, Place::Node(wait), words);
    // One with a fault is not valid, and that is enough.
    draft.data(wait).time = Some(normal(0.0, f64::INFINITY));
    never_found(&draft, FindingKind::OftenNegative);
}

#[test]
fn an_element_that_no_way_leads_to_is_told() {
    let (mut draft, _, check, end) = Draft::sound();
    let lost = draft.node("Archive", Kind::Throw(Trigger::None));
    draft.flow(lost, end);
    found_from(&draft, Level::Validation, FindingKind::NotReached, Weight::Warns, Place::Node(lost), "No token can reach Archive.");
    draft.flow(check, lost);
    never_found(&draft, FindingKind::NotReached);
}

#[test]
fn a_way_leads_through_sub_processes_and_edges_and_over_links() {
    let (mut draft, _, check, end) = Draft::sound();
    let pay = draft.node("Pay", sub_process());
    draft.flow(check, pay);
    draft.flow(pay, end);
    let begin = draft.inside(pay, "Begin", Kind::Start(Trigger::None));
    let jump = draft.inside(pay, "Jump", Kind::Throw(link("a")));
    let land = draft.inside(pay, "Land", Kind::Catch(link("a")));
    let last = draft.inside(pay, "Last", Kind::End(Trigger::None));
    draft.flow(begin, jump);
    draft.flow(land, last);
    let late = draft.node("Late", on(pay, Trigger::Timer));
    let after = draft.node("After", Kind::End(Trigger::None));
    draft.flow(late, after);
    never_found(&draft, FindingKind::NotReached);
    // From a gateway that nothing leads to, there is no way into the sub-process, so none to what is inside, on its edge and after that.
    let block = draft.node("Block", Kind::Gateway(Gateway::Exclusive));
    draft.model.flows[2].from = block;
    let found: Vec<Place> = of_kind(&draft, Level::Validation, FindingKind::NotReached).into_iter().map(|finding| finding.at).collect();
    assert_eq!(found, [pay, begin, jump, land, last, late, after, block].map(Place::Node));
}

/// What does not run stops the simulation by itself. That no token comes past it is no fault of the drawing.
#[test]
fn what_stands_behind_or_in_an_element_that_does_not_run_is_not_told_as_out_of_reach() {
    let (mut draft, _, _, end) = Draft::sound();
    let first = draft.node("First answer", Kind::Unsupported(Unsupported::StartingGateway));
    let answer = draft.node("Answer", Kind::Catch(Trigger::Message));
    draft.flow(first, answer);
    draft.flow(answer, end);
    let refund = draft.node("Refund", Kind::Unsupported(Unsupported::EventSubProcess));
    draft.inside(refund, "Begin", Kind::Start(Trigger::Message));
    never_found(&draft, FindingKind::NotReached);
    let lost = draft.inside(refund, "Lost", Kind::End(Trigger::None));
    let found: Vec<Place> = of_kind(&draft, Level::Validation, FindingKind::NotReached).into_iter().map(|finding| finding.at).collect();
    assert_eq!(found, [Place::Node(lost)]);
}

#[test]
fn a_loop_marker_is_told() {
    let (mut draft, _, check, _) = Draft::sound();
    let marked = Activity { receives: false, repeats: true };
    let words = "The loop marker of Check is not simulated. Draw the loop with a flow.";
    for kind in [Kind::Activity(marked), Kind::SubProcess(marked)] {
        draft.model.nodes[check.at()].kind = kind;
        found_from(&draft, Level::Validation, FindingKind::LoopMarker, Weight::Warns, Place::Node(check), words);
    }
}

// ---- the list as a whole ----

#[test]
fn findings_stand_in_the_order_of_the_drawing_and_are_the_same_each_time() {
    let mut draft = full();
    draft.scenario.warm_up = span(-1.0, TimeUnit::Day);
    draft.scenario.resources[0].fixed_cost = -1.0;
    draft.scenario.flows[3] = Some(2.0);
    draft.data(NodeId(1)).time = None;
    draft.data(NodeId(3)).probability = None;
    draft.model.nodes[1].kind = Kind::Activity(Activity { receives: false, repeats: true });
    let lost = draft.node("Lost", task());
    draft.flow(lost, lost);
    let found = draft.findings(Level::Resources);
    let places: Vec<Place> = found.iter().map(|finding| finding.at).collect();
    let [check, late, lost] = [NodeId(1), NodeId(3), lost].map(Place::Node);
    assert_eq!(places, [Place::Model, check, check, late, lost, lost, Place::Flow(FlowId(3)), Place::Resource(ResourceId(0))]);
    for _ in 0..3 {
        assert_eq!(draft.findings(Level::Resources), found);
    }
}

#[test]
fn a_scenario_of_another_model_is_refused() {
    let (draft, ..) = Draft::sound();
    let refusal = |change: fn(&mut Draft), level: Level| {
        let mut draft = draft.clone();
        change(&mut draft);
        check(&draft.model, &draft.scenario, level).map(|found| found.len()).map_err(|refusal| (refusal.kind, refusal.to_string()))
    };
    let lists = |words: &str| Err((RefusalKind::Lists, format!("This process cannot be simulated: its scenario has values for {words}.")));
    assert_eq!(refusal(|d| d.scenario.nodes.truncate(2), Level::Validation), lists("2 elements, and it has 3"));
    assert_eq!(refusal(|d| d.scenario.flows.push(None), Level::Validation), lists("3 sequence flows, and it has 2"));
    let nobody: fn(&mut Draft) = |d| d.needs(NodeId(1), How::All, &[(ResourceId(0), 1)]);
    let words = "This process cannot be simulated: an activity needs a resource that is not there.".to_owned();
    assert_eq!(refusal(nobody, Level::Resources), Err((RefusalKind::Missing, words)));
    // A level before that one does not look at resources.
    assert_eq!(refusal(nobody, Level::Time), Ok(0));
}

/// A chain of `nodes` tasks after a start, and `flows` flows more between two gateways.
fn long(nodes: usize, flows: usize) -> (Model, Scenario) {
    let mut draft = Draft::new();
    let mut last = draft.start("Start", 1);
    for _ in 1..nodes {
        let next = draft.node("", task());
        draft.flow(last, next);
        last = next;
    }
    let [from, to] = ["From", "To"].map(|name| draft.node(name, Kind::Gateway(Gateway::Event)));
    draft.flow(last, from);
    for _ in 0..flows {
        draft.flow(from, to);
        draft.model.flows.last_mut().unwrap().rule = FlowRule::Condition;
    }
    (draft.model, draft.scenario)
}

/// A sub-process with `events` error end events inside and as many error events on its edge.
fn failing(events: usize) -> (Model, Scenario) {
    let mut draft = Draft::new();
    draft.start("Start", 1);
    let pay = draft.node("Pay", sub_process());
    for _ in 0..events {
        draft.inside(pay, "", Kind::End(Trigger::Error));
        draft.node("", on(pay, Trigger::Error));
    }
    (draft.model, draft.scenario)
}

/// A count, never a time: four times the process takes four times the steps, and not sixteen.
#[test]
fn a_check_takes_steps_that_grow_with_the_elements_and_the_flows() {
    let steps = |(model, scenario): (Model, Scenario)| steps_of(|| assert!(checked(&model, &scenario, Level::Resources).is_ok()));
    let grows = |few: u64, many: u64, size: usize, what: &str| {
        assert!(few > 100 && many <= few * 4 + 100, "{what}: {few} steps, then {many}");
        assert!(many < 60 * size as u64, "{what}: {many} steps");
    };
    for (nodes, flows) in [(4_800, 0), (400, 7_200), (4_000, 3_600)] {
        grows(steps(long(nodes / 4, flows / 4)), steps(long(nodes, flows)), nodes + flows, &format!("{nodes} elements and {flows} flows"));
    }
    grows(steps(failing(600)), steps(failing(2_400)), 4_800, "4,800 events");
}

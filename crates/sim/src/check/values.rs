//! Whether every value that this level reads is in its range.
//!
//! A value on an element that does not take it is passed over, so it has no finding either.

use super::findings::Findings;
use super::shares::takes_probability;
use super::subject::Subject;
use super::{FindingKind, Input, Place};
use crate::ids::{FlowId, Position as _, ResourceId};
use crate::level::Level;
use crate::limits::{MAX_ARRIVALS, MAX_COST, MAX_NEEDS_EACH, MAX_QUANTITY};
use crate::model::Kind;
use crate::scenario::{NodeData, Resource, Span};
use crate::tally;
use crate::time::Ticks;
use crate::words::{count, element, resource};

/// What a probability has to be.
const PROBABILITY: &str = "A probability is from 0 to 1.";

/// Every value of the scenario itself, of the elements, of the sequence flows and of the resources.
pub(super) fn check(subject: &Subject, found: &mut Findings) {
    spans(subject, found);
    starts(subject, found);
    elements(subject, found);
    flows(subject, found);
    if subject.level >= Level::Resources {
        for (at, resource) in subject.scenario.resources.iter().enumerate() {
            of_resource(Place::Resource(ResourceId::of(at)), resource, found);
        }
    }
}

/// The duration is some time and the warm-up a time, and the second ends before the first. The first level reads neither.
fn spans(subject: &Subject, found: &mut Findings) {
    if subject.level < Level::Time {
        return;
    }
    let ticks = |span: Span| Ticks::of(span.value, span.unit);
    let nothing = |span: Span| (ticks(span) == Ticks::ZERO).then(|| "It must be above zero.".to_owned());
    let (duration, warm_up) = (subject.scenario.duration, subject.scenario.warm_up);
    let faults = [
        (Input::Duration, "The duration", duration.and_then(|span| span.fault().map(|fault| fault.to_string()).or_else(|| nothing(span)))),
        (Input::WarmUp, "The warm-up", warm_up.and_then(|span| span.fault()).map(|fault| fault.to_string())),
    ];
    let sound = faults.iter().all(|(.., fault)| fault.is_none());
    for (input, what, fault) in faults {
        if let Some(fault) = fault {
            not_valid(found, Place::Model, input, what, &fault);
        }
    }
    if let (true, Some(duration), Some(warm_up)) = (sound, duration, warm_up)
        && ticks(warm_up) >= ticks(duration)
    {
        found.stops(Place::Model, FindingKind::LongWarmUp, "The warm-up is as long as the run.");
    }
}

/// The arrivals and the intervals of what starts a process.
fn starts(subject: &Subject, found: &mut Findings) {
    for (id, node, data) in subject.starts() {
        let at = Place::Node(id);
        if data.arrivals.is_some_and(|arrivals| arrivals > MAX_ARRIVALS) {
            let range = format!("Arrivals are a whole number from 0 to {}.", count(MAX_ARRIVALS));
            not_valid(found, at, Input::Arrivals, &format!("The number of arrivals of {}", element(node)), &range);
        }
        if let Some(fault) = subject.interval(data).and_then(|interval| interval.fault()) {
            not_valid(found, at, Input::Interval, &format!("The arrival interval of {}", element(node)), &fault.to_string());
        }
    }
}

/// The probabilities, times, costs and needs of the elements that take them.
fn elements(subject: &Subject, found: &mut Findings) {
    for (id, node, data) in subject.each() {
        let at = Place::Node(id);
        let who = || element(node);
        if matches!(node.kind, Kind::Boundary { .. }) && data.probability.is_some_and(|share| !(0.0..=1.0).contains(&share)) {
            not_valid(found, at, Input::Probability, &format!("The probability of {}", who()), PROBABILITY);
        }
        if subject.level >= Level::Time
            && let Some(fault) = data.time.as_ref().and_then(|time| time.fault())
        {
            let fault = fault.to_string();
            match node.kind {
                Kind::Catch(_) | Kind::Boundary { .. } => not_valid(found, at, Input::Time, &format!("The time until {} happens", who()), &fault),
                _ if subject.works_itself(id, &node.kind) => not_valid(found, at, Input::Time, &format!("The processing time of {}", who()), &fault),
                _ => {}
            }
        }
        if subject.level >= Level::Resources && node.kind.is_work() {
            cost(found, at, Input::FixedCost, data.fixed_cost, || format!("The fixed cost of {}", who()));
            if subject.works_itself(id, &node.kind) {
                needs(subject, data, &who, |what, reason| not_valid(found, at, Input::Needs, what, reason));
            }
        }
    }
}

/// The needs of one activity: not too many, and none of too many units. `tell` gets what is not valid and why.
fn needs(subject: &Subject, data: &NodeData, who: &dyn Fn() -> String, mut tell: impl FnMut(&str, &str)) {
    let of = data.needs.as_ref().map_or(&[][..], |needs| &needs.of);
    if of.len() > MAX_NEEDS_EACH {
        let range = format!("An activity names up to {} resources, and it names {}.", count(MAX_NEEDS_EACH), count(of.len()));
        tell(&format!("The list of resources of {}", who()), &range);
        return;
    }
    for need in of {
        tally::step();
        if need.quantity > MAX_QUANTITY {
            let name = subject.scenario.resources.get(need.resource.at()).map_or_else(String::new, |it| resource(&it.name));
            tell(&format!("The quantity of {name} that {} needs", who()), &quantity_range());
        }
    }
}

/// The probabilities of the sequence flows that take one.
fn flows(subject: &Subject, found: &mut Findings) {
    for (at, (flow, share)) in subject.model.flows.iter().zip(&subject.scenario.flows).enumerate() {
        tally::step();
        let (Some(from), Some(to)) = (subject.model.node(flow.from), subject.model.node(flow.to)) else { continue };
        if takes_probability(&from.kind, flow) && share.is_some_and(|share| !(0.0..=1.0).contains(&share)) {
            let what = format!("The probability of the flow from {} to {}", element(from), element(to));
            not_valid(found, Place::Flow(FlowId::of(at)), Input::Probability, &what, PROBABILITY);
        }
    }
}

/// The quantity and the costs of a resource.
fn of_resource(at: Place, it: &Resource, found: &mut Findings) {
    if it.quantity > MAX_QUANTITY {
        not_valid(found, at, Input::Quantity, &format!("The quantity of {}", resource(&it.name)), &quantity_range());
    }
    cost(found, at, Input::FixedCost, Some(it.fixed_cost), || format!("The fixed cost of {}", resource(&it.name)));
    cost(found, at, Input::UnitCost, Some(it.unit_cost), || format!("The cost per time unit of {}", resource(&it.name)));
}

/// Tells of a cost that is outside its range.
fn cost(found: &mut Findings, at: Place, input: Input, cost: Option<f64>, what: impl Fn() -> String) {
    if cost.is_some_and(|cost| !(0.0..=MAX_COST).contains(&cost)) {
        not_valid(found, at, input, &what(), "A cost is from 0 to 1,000,000,000,000,000.");
    }
}

fn quantity_range() -> String {
    format!("A quantity is a whole number from 0 to {}.", count(MAX_QUANTITY))
}

/// Tells that `what` is not valid, and why.
fn not_valid(found: &mut Findings, at: Place, input: Input, what: &str, why: &str) {
    found.stops(at, FindingKind::NotValid(input), format!("{what} is not valid. {why}"));
}

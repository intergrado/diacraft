//! What the simulation cannot run, or not as it is drawn.

use super::findings::Findings;
use super::subject::Subject;
use super::{FindingKind, Place};
use crate::ids::{NodeId, Position as _};
use crate::model::{Activity, Gateway, Kind, Trigger};
use crate::tally;
use crate::words::{count, element, element_first, named};

/// Kinds that are not simulated, what follows an event-based gateway, links that lead nowhere, and loop markers.
pub(super) fn check(subject: &Subject, found: &mut Findings) {
    after_event_gateways(subject, found);
    for (id, node, _) in subject.each() {
        let at = Place::Node(id);
        match &node.kind {
            Kind::Unsupported(kind) => {
                let who = named(node).unwrap_or_else(|| "An element without a name".to_owned());
                let words = format!("{who} is {}. The simulation cannot run it.", node.kind.words());
                found.stops(at, FindingKind::Unsupported(*kind), words);
            }
            Kind::Throw(Trigger::Link(_)) | Kind::End(Trigger::Link(_)) => match subject.graph.link_catchers(id).len() {
                0 => found.stops(at, FindingKind::LinkNotCaught, format!("No link event catches {}.", element(node))),
                1 => {}
                2 => found.stops(at, FindingKind::LinkCaughtTwice, format!("Two link events catch {}.", element(node))),
                many => found.stops(at, FindingKind::LinkCaughtTwice, format!("{} link events catch {}.", count(many), element(node))),
            },
            Kind::Activity(Activity { repeats: true, .. }) | Kind::SubProcess(Activity { repeats: true, .. }) => {
                let words = format!("The loop marker of {} is not simulated. Draw the loop with a flow.", element(node));
                found.warns(at, FindingKind::LoopMarker, words);
            }
            _ => {}
        }
    }
}

/// Only what can win the race may follow an event-based gateway: an event that waits for a message, a signal, a time or a condition, or an activity
/// that receives. An event of any other trigger is a condition there. Each element is told once for each gateway.
fn after_event_gateways(subject: &Subject, found: &mut Findings) {
    let mut told: Vec<Option<NodeId>> = vec![None; subject.model.nodes.len()];
    for (id, node, _) in subject.each() {
        let waits = match &node.kind {
            Kind::Catch(trigger) => matches!(trigger, Trigger::Message | Trigger::Signal(_) | Trigger::Timer | Trigger::Other),
            Kind::Activity(activity) => activity.receives,
            _ => false,
        };
        if waits {
            continue;
        }
        for flow in subject.graph.incoming(id) {
            tally::step();
            let Some(from) = subject.model.flows.get(flow.at()).map(|flow| flow.from) else { continue };
            let Some(gateway) = subject.model.node(from).filter(|gateway| gateway.kind == Kind::Gateway(Gateway::Event)) else { continue };
            let Some(last) = told.get_mut(from.at()) else { continue };
            if last.replace(id) != Some(id) {
                let gateway = named(gateway).map_or_else(|| element(gateway), |name| format!("the event-based gateway {name}"));
                let who = element_first(node);
                let words = format!("{who} follows {gateway}. Only a message, a signal, a timer, a condition or a receive task can follow it.");
                found.stops(Place::Node(id), FindingKind::AfterEventGateway, words);
            }
        }
    }
}

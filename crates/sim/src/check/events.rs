//! Events on an edge whose probabilities make too much, and events that wait for what nobody sends.

use super::findings::Findings;
use super::probabilities::SUM_MISS;
use super::subject::Subject;
use super::{FindingKind, Place};
use crate::ids::{NodeId, Position as _};
use crate::level::Level;
use crate::model::{Kind, Trigger};
use crate::tally;
use crate::words::{element, percent};

/// Of the events on an edge that interrupt at most one happens by its probability, so these make no more than 1. A catching event without a sender
/// passes after its time, which is hardly what is meant in a drawing where others send.
pub(super) fn check(subject: &Subject, found: &mut Findings) {
    let sends = subject.model.messages.iter().any(|message| message.from != message.to);
    let throws = subject.model.nodes.iter().any(|node| matches!(node.kind.thrown(), Some(Trigger::Signal(_))));
    for (id, node, _) in subject.each() {
        let at = Place::Node(id);
        if let Some(sum) = too_much(subject, id) {
            let words = format!("The probabilities of the events on {} add up to {}.", element(node), percent(sum));
            found.stops(at, FindingKind::EdgeProbabilities, words);
        }
        let others_send = match &node.kind {
            Kind::Catch(Trigger::Message) => sends,
            Kind::Catch(Trigger::Signal(_)) => throws,
            _ => false,
        };
        if others_send && !subject.graph.has_sender(id) {
            let words = format!("No one sends the message that {} waits for. It passes after its time.", element(node));
            found.warns(at, FindingKind::NoSender, words);
        }
    }
}

/// What the probabilities of the interrupting events on the edge of `host` add up to when it is more than 1. Those that happen by a sender or by a
/// time that this level reads do not count, and one that is no probability has a finding of its own.
fn too_much(subject: &Subject, host: NodeId) -> Option<f64> {
    let mut sum = 0.0;
    for id in subject.graph.boundaries(host) {
        tally::step();
        let (Some(node), Some(data)) = (subject.model.node(*id), subject.scenario.nodes.get(id.at())) else { continue };
        let has_time = subject.level >= Level::Time && data.time.is_some();
        let by_chance = !(has_time || subject.graph.has_sender(*id) || subject.graph.takes_error(*id));
        if let (Kind::Boundary { interrupts: true, .. }, true, Some(share)) = (&node.kind, by_chance, data.probability) {
            if !(0.0..=1.0).contains(&share) {
                return None;
            }
            sum += share;
        }
    }
    (sum > 1.0 + SUM_MISS).then_some(sum)
}

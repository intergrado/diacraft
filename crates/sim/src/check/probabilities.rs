//! Whether the probabilities after a gateway add up.

use super::findings::Findings;
use super::subject::Subject;
use super::{FindingKind, Place};
use crate::ids::Position as _;
use crate::model::{Gateway, Kind};
use crate::tally;
use crate::words::{element, percent};

/// How far a sum of shares may miss 1: the last digits of a float are no miss.
pub(super) const SUM_MISS: f64 = 1e-9;

/// After an exclusive or an event-based gateway one flow is taken, so its probabilities never pass 1, and are 1 when every flow has one.
pub(super) fn check(subject: &Subject, found: &mut Findings) {
    for (id, node, _) in subject.each() {
        if !matches!(node.kind, Kind::Gateway(Gateway::Exclusive | Gateway::Event)) {
            continue;
        }
        let flows = subject.graph.outgoing(id);
        let (mut sum, mut set) = (0.0, 0);
        for flow in flows {
            tally::step();
            if let Some(share) = subject.scenario.flows.get(flow.at()).copied().flatten() {
                sum += share;
                set += 1;
            }
        }
        // A share outside 0 to 1 has a finding of its own.
        let sound =
            flows.iter().filter_map(|flow| subject.scenario.flows.get(flow.at()).copied().flatten()).all(|share| (0.0..=1.0).contains(&share));
        if sound && set > 0 && (sum > 1.0 + SUM_MISS || (set == flows.len() && sum < 1.0 - SUM_MISS)) {
            let words = format!("The probabilities after {} add up to {}. They must add up to 100 %.", element(node), percent(sum));
            found.stops(Place::Node(id), FindingKind::Probabilities, words);
        }
    }
}

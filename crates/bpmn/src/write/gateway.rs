//! The gateways.

use super::model::{Gateway, Node};
use super::part::Part;
use super::says::Says;
use super::writer::Writer;

impl Writer<'_> {
    pub(super) fn gateway(&mut self, node: &Node, gateway: Gateway) {
        let common = &node.common;
        let element = match gateway {
            Gateway::Exclusive => "bpmn:exclusiveGateway",
            Gateway::Inclusive => "bpmn:inclusiveGateway",
            Gateway::Parallel => "bpmn:parallelGateway",
            Gateway::Complex => "bpmn:complexGateway",
            Gateway::EventBased | Gateway::ExclusiveEventStart | Gateway::ParallelEventStart => "bpmn:eventBasedGateway",
        };
        let may_have_default = matches!(gateway, Gateway::Exclusive | Gateway::Inclusive | Gateway::Complex);
        if node.default.is_some() && !may_have_default {
            return self.fault("a gateway that takes every way or waits for an event has a default flow");
        }
        let attributes = |writer: &mut Self| {
            writer.out.said("name", &common.name);
            if matches!(gateway, Gateway::ExclusiveEventStart | Gateway::ParallelEventStart) {
                writer.out.attribute("instantiate", "true");
            }
            if gateway == Gateway::ParallelEventStart {
                writer.out.attribute("eventGatewayType", "Parallel");
            }
            if let Some(default) = node.default {
                writer.refer("default", (default, Part::Itself));
            }
        };
        self.model(element, (common.key, Part::Itself), Says::of(common), attributes, |writer| writer.node_parts(common));
    }
}

/// The word for the direction of a gateway whose details say `kept`, now that so many flows come in and so many go out. It is the kept one as long as that is true of the flows, and
/// then the one that is. `None` when none is, or when the file said that it says nothing.
pub(super) fn direction(kept: &str, incoming: usize, outgoing: usize) -> Option<&'static str> {
    let (joins, splits) = (incoming > 1, outgoing > 1);
    let fits = |word: &str| match word {
        "Converging" => !splits,
        "Diverging" => !joins,
        "Mixed" => joins && splits,
        _ => false,
    };
    let known = ["Converging", "Diverging", "Mixed"];
    let kept = known.into_iter().find(|word| *word == kept)?;
    if fits(kept) {
        return Some(kept);
    }
    (joins || splits).then(|| known.into_iter().find(|word| fits(word))).flatten()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/write/gateway/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/bpmn/src/write/gateway/kani_proofs.rs"]
mod kani_proofs;

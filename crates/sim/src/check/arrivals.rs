//! Whether tokens come in, and whether they ever stop.

use super::findings::Findings;
use super::subject::Subject;
use super::{FindingKind, Place};
use crate::words::element_first;

/// Something starts, some start gets tokens, none gets them for ever, and none is forgotten beside others.
pub(super) fn check(subject: &Subject, found: &mut Findings) {
    if subject.graph.entries(None).is_empty() {
        found.stops(Place::Model, FindingKind::NoStart, "The process has no start event.");
        return;
    }
    if !subject.starts().any(|(.., data)| subject.gets_tokens(data)) {
        found.stops(Place::Model, FindingKind::NoArrivals, "No token arrives. Give a start event its arrivals.");
        return;
    }
    for (id, node, data) in subject.starts() {
        if !subject.gets_tokens(data) {
            // A message or a signal starts it in its case.
            if !subject.graph.has_sender(id) {
                let words = format!("{} gets no tokens. Give it a number of arrivals.", element_first(node));
                found.missing(Place::Node(id), FindingKind::NoTokens, words);
            }
        } else if data.arrivals.is_none() {
            let at_once = subject.interval(data).is_some_and(|interval| interval.fault().is_none() && interval.is_never_any_time());
            if subject.scenario.duration.is_none() || at_once {
                let words = format!("{} never stops. Give it a number of arrivals, or give the scenario a duration.", element_first(node));
                found.stops(Place::Node(id), FindingKind::NeverStops, words);
            }
        }
    }
}

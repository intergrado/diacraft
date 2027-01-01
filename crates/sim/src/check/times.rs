//! Times that are missing, and times that are not what they seem.

use super::findings::Findings;
use super::subject::Subject;
use super::{FindingKind, Place};
use crate::level::Level;
use crate::model::Kind;
use crate::scenario::{Distribution, Timing};
use crate::words::{element, element_first};

/// How many deviations the mean of a normal distribution stands above 0 when its draws are seldom below it.
const DEVIATIONS: f64 = 3.0;

/// An activity without a time, and a normal distribution that often draws none.
pub(super) fn check(subject: &Subject, found: &mut Findings) {
    if subject.level < Level::Time {
        return;
    }
    for (id, node, data) in subject.each() {
        let works = subject.works_itself(id, &node.kind);
        if works && data.time.is_none() {
            let words = format!("{} has no processing time. It takes none.", element_first(node));
            found.missing(Place::Node(id), FindingKind::NoTime, words);
        }
        let takes = works || matches!(node.kind, Kind::Catch(_) | Kind::Boundary { .. });
        if takes && data.time.as_ref().is_some_and(is_often_negative) {
            often_negative(found, Place::Node(id), &format!("The time of {}", element(node)));
        }
    }
    for (id, node, data) in subject.starts() {
        if subject.interval(data).is_some_and(is_often_negative) {
            often_negative(found, Place::Node(id), &format!("The arrival interval of {}", element(node)));
        }
    }
}

/// Whether it is a normal distribution without a fault whose mean stands less than three deviations above 0.
fn is_often_negative(timing: &Timing) -> bool {
    matches!(timing.draw, Distribution::Normal { mean, deviation } if timing.fault().is_none() && mean < DEVIATIONS * deviation)
}

fn often_negative(found: &mut Findings, at: Place, what: &str) {
    found.warns(at, FindingKind::OftenNegative, format!("{what} often comes out below zero. Such a time counts as 0."));
}

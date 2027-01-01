//! Whether there is enough of what the activities need.

use super::findings::Findings;
use super::subject::Subject;
use super::{FindingKind, Place};
use crate::ids::{Position as _, ResourceId};
use crate::level::Level;
use crate::model::Node;
use crate::scenario::{How, Needs};
use crate::tally;
use crate::words::{count, element_first, resource};

/// There is a resource, and no activity waits for more of one than there is. It would wait for ever.
pub(super) fn check(subject: &Subject, found: &mut Findings) {
    if subject.level < Level::Resources {
        return;
    }
    if subject.scenario.resources.is_empty() {
        found.missing(Place::Model, FindingKind::NoResources, "The process has no resources.");
        return;
    }
    for (id, node, data) in subject.each() {
        let Some(needs) = data.needs.as_ref().filter(|_| subject.works_itself(id, &node.kind)) else { continue };
        for (resource, quantity) in lacking(subject, needs) {
            found.warns(Place::Node(id), FindingKind::TooFew, words(subject, node, resource, quantity));
        }
    }
}

/// What there is too little of, with the quantity that is needed: each resource that has less than all needs of it together, or for alternatives the
/// first, when none has enough.
fn lacking(subject: &Subject, needs: &Needs) -> Vec<(ResourceId, u64)> {
    let mut wanted: Vec<(ResourceId, u64)> = Vec::new();
    // A longer list is not valid, and the check says so elsewhere.
    for need in needs.of.iter().filter(|need| need.quantity > 0).take(crate::limits::MAX_NEEDS_EACH) {
        tally::step();
        match wanted.iter_mut().find(|(resource, _)| *resource == need.resource) {
            // One resource named twice is needed twice, but as an alternative to itself it is the first that counts.
            Some((_, quantity)) if needs.how == How::All => *quantity += u64::from(need.quantity),
            Some(_) => {}
            None => wanted.push((need.resource, u64::from(need.quantity))),
        }
    }
    let named = wanted.len();
    wanted.retain(|(resource, quantity)| *quantity > there_are(subject, *resource));
    if needs.how == How::Any {
        wanted.truncate(usize::from(wanted.len() == named));
    }
    wanted
}

/// How many units of `resource` the scenario has.
fn there_are(subject: &Subject, resource: ResourceId) -> u64 {
    subject.scenario.resources.get(resource.at()).map_or(0, |resource| u64::from(resource.quantity))
}

fn words(subject: &Subject, node: &Node, id: ResourceId, quantity: u64) -> String {
    let name = subject.scenario.resources.get(id.at()).map_or_else(String::new, |it| resource(&it.name));
    let there = match there_are(subject, id) {
        0 => "there is none".to_owned(),
        1 => "there is 1".to_owned(),
        many => format!("there are {}", count(many)),
    };
    format!("{} needs {} of {name}, and {there}. Its tokens wait for ever.", element_first(node), count(quantity))
}

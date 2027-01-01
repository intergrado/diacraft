//! What is wrong with a process and its scenario before a run, in words.

mod arrivals;
mod elements;
mod events;
mod finding;
mod findings;
mod fit;
mod kind;
mod place;
mod probabilities;
mod reach;
mod refusal;
mod resources;
mod shares;
mod subject;
mod times;
mod values;

pub use finding::{Finding, Weight};
pub use kind::{FindingKind, Input};
pub use place::Place;
pub use refusal::{Refusal, RefusalKind};
pub use shares::shares;
pub(crate) use shares::shares_on;

use crate::graph::Graph;
use crate::level::Level;
use crate::model::Model;
use crate::scenario::Scenario;
use findings::Findings;
use subject::Subject;

/// The parts of a check, each a subject of its own. They tell what they find in any order.
const PARTS: [fn(&Subject, &mut Findings); 8] =
    [elements::check, probabilities::check, events::check, values::check, arrivals::check, times::check, resources::check, reach::check];

/// Everything there is to say of `scenario` for `model` at `level`: what stops a run, what is missing and runs with its default, and what a person
/// should know.
///
/// The findings stand in the order of the elements, then the sequence flows, then the resources, after those of the whole model, and are the same
/// each time. A level looks at its own values and those of the levels before it. There are at most [`MAX_FINDINGS`](crate::limits::MAX_FINDINGS): of
/// more, those that stop a run are kept first.
///
/// # Errors
/// The model is over a limit or has a broken reference, or the scenario does not belong to it. That is a fault of the program that made them, and no
/// person can mend it.
pub fn check(model: &Model, scenario: &Scenario, level: Level) -> Result<Vec<Finding>, Refusal> {
    checked(model, scenario, level).map(|(_, findings)| findings)
}

/// The findings of [`check`] with the graph that they were found on, which a run keeps.
pub(crate) fn checked(model: &Model, scenario: &Scenario, level: Level) -> Result<(Graph, Vec<Finding>), Refusal> {
    let graph = Graph::new(model)?;
    fit::fits(model, scenario, level)?;
    let subject = Subject { model, scenario, graph: &graph, level };
    let mut findings = Findings::default();
    for part in PARTS {
        part(&subject, &mut findings);
    }
    Ok((graph, findings.in_order()))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sim/src/check/tests.rs"]
mod tests;

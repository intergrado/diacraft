//! Events that BPMN does not let stand on the activity they are attached to.

use diacraft_bpmn::model::{Position, Trigger};
use diacraft_doc::Page;

use super::Compared;
use super::reads::{ProcessReads, Stop};
use crate::solutions::process::graph::{Element, ElementKind};

/// The attached events of a type and a trigger that may not be there. An event that is glued to one activity and stands on the edge of a sub-process is attached to the first.
pub(super) fn not_allowed(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    let read = reads.page(page)?;
    reads.charge(read.graph.elements.len())?;
    let mut raised = Vec::new();
    let mut looked_at = 0_usize;
    for (at, event) in read.elements() {
        let activity = read.graph.glued_to(at).or(event.attached_to).and_then(|activity| read.graph.elements.get(activity));
        let Some(activity) = activity else { continue };
        looked_at = looked_at.saturating_add(1);
        if is_known(event) && is_raised(event.kind, activity.kind) {
            raised.push(event.shape);
        }
    }
    Ok(read.compared(raised, looked_at))
}

/// Whether the rows of the event say its type and its trigger: a word that is no kind is told as the first kind.
fn is_known(event: &Element) -> bool {
    !(event.odd_kinds.position || event.odd_kinds.trigger)
}

/// Whether an event of the kind `event` may not be attached to an activity of the kind `activity`, and no rule of `BPMN 2.0` says so of it: `CancelOutsideOfTransaction` does of an interrupting
/// Cancel event, `LinkOrNoneOnBoundary` of an interrupting event with no trigger or a link, and `IntermediateThrowingOnBoundary` of a throwing one.
fn is_raised(event: ElementKind, activity: ElementKind) -> bool {
    let ElementKind::Event { position, trigger } = event else { return false };
    match position {
        Position::Start | Position::StartNonInterrupting | Position::End => !activity.is_expanded(),
        Position::Intermediate => trigger == Trigger::Terminate,
        Position::IntermediateNonInterrupting => !may_go_on(trigger),
        Position::IntermediateThrowing => false,
    }
}

/// Whether an attached event of the trigger may leave its activity running: it has the form with the dashed border.
fn may_go_on(trigger: Trigger) -> bool {
    matches!(
        trigger,
        Trigger::Message
            | Trigger::Timer
            | Trigger::Escalation
            | Trigger::Conditional
            | Trigger::Signal
            | Trigger::Multiple
            | Trigger::ParallelMultiple
    )
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/validate/process_rules/attached/tests.rs"]
mod tests;

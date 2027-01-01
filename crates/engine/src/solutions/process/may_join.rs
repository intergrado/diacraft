//! Which BPMN shapes a flow may join, and why not. It is asked of a page that is read as a process, changes nothing and runs no command.
//!
//! The rules of a sequence flow stand in `sequence` and those of a message flow in `message`, each in the order in which they are tried. The first that applies is the answer.
//! A person who draws has not said everything yet, so two things wait: a rule about both ends while one is glued to nothing, and a rule about the trigger or the task type of a
//! shape that is only being made.

mod end;
mod flow_kind;
mod fresh;
mod joined;
mod message;
mod pair;
mod reason;
mod sequence;

pub(crate) use flow_kind::FlowKind;
pub(crate) use fresh::Fresh;
pub(crate) use joined::Joined;

use diacraft_bpmn::model::Direction;

use end::End;
use pair::Pair;
use reason::Reason;

use super::graph::{ProcessGraph, Side};

/// Why BPMN forbids a flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Refusal {
    pub(crate) reason: Reason,
    /// The kind of flow that was asked about.
    pub(crate) kind: FlowKind,
    /// The `ID` of the element it was to leave; `None` for a loose end and for a shape that is not made yet.
    pub(crate) from: Option<u32>,
    pub(crate) to: Option<u32>,
}

/// A rule: the reason it gives for a refusal, and when it applies.
struct Row {
    reason: Reason,
    /// Whether it asks about both ends. It then waits while one of them is loose.
    needs_both: bool,
    applies: fn(&Pair<'_>) -> bool,
}

/// Whether BPMN allows a flow of the kind `kind` from `from` to `to`, on the page that `graph` was read from. The flow `except` is the one that is being changed: what it joins
/// so far does not count. Nothing is asked of a flow with an end at a shape that is no BPMN element, and an association is never refused.
pub(crate) fn may_join(graph: &ProcessGraph, kind: FlowKind, from: Joined, to: Joined, except: Option<u32>) -> Result<(), Refusal> {
    let rows = match kind {
        FlowKind::Sequence => sequence::ROWS,
        FlowKind::Message => message::ROWS,
        FlowKind::Association(_) => return Ok(()),
    };
    if [from, to].contains(&Joined::Plain) {
        return Ok(());
    }
    let pair = Pair { graph, from: End::of(graph, from, Side::Outgoing), to: End::of(graph, to, Side::Incoming), except };
    let has_both = pair.both().is_some();
    let Some(row) = rows.iter().find(|row| (has_both || !row.needs_both) && (row.applies)(&pair)) else { return Ok(()) };
    let shape = |end: Option<End>| graph.elements.get(end?.element?).map(|element| element.shape);
    Err(Refusal { reason: row.reason, kind, from: shape(pair.from), to: shape(pair.to) })
}

/// The kind of a new flow from `from` to `to`: the first of a sequence flow, a message flow and an association that fits. When none does, the sequence flow's refusal is
/// the answer. The caller asks nothing for an end at a shape that is no BPMN element: such a connector is a plain line.
pub(crate) fn first_allowed(graph: &ProcessGraph, from: Joined, to: Joined) -> Result<FlowKind, Refusal> {
    let Err(refusal) = may_join(graph, FlowKind::Sequence, from, to, None) else { return Ok(FlowKind::Sequence) };
    if may_join(graph, FlowKind::Message, from, to, None).is_ok() {
        return Ok(FlowKind::Message);
    }
    association(graph, from, to).map(FlowKind::Association).ok_or(refusal)
}

/// The direction of the association that joins the two, when they are one of the three pairs that an association is for: a note and anything, data and a flow object, and a catching
/// compensation event and its activity. A loose end fits a note and data alone.
fn association(graph: &ProcessGraph, from: Joined, to: Joined) -> Option<Direction> {
    let (from, to) = (End::of(graph, from, Side::Outgoing), End::of(graph, to, Side::Incoming));
    let Some((from, to)) = from.zip(to) else {
        let end = from.or(to)?;
        return if end.is_note() { Some(Direction::None) } else { end.is_data().then_some(Direction::One) };
    };
    let are = |one: fn(&End) -> bool, other: fn(&End) -> bool| (one(&from) && other(&to)) || (one(&to) && other(&from));
    if from.is_note() || to.is_note() {
        return Some(Direction::None);
    }
    let is_directed = are(End::is_data, |end| end.kind.is_flow_object()) || are(End::is_catching_compensation, End::is_for_compensation);
    is_directed.then_some(Direction::One)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/may_join/tests.rs"]
mod tests;

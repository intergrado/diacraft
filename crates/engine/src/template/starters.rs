//! The five finished BPMN processes a drawing can start from: a table for each, and the function that draws any of them on the template's empty page
//! by the commands a person's work runs, in a session of its own (`cmd/file/starter.rs`), so what a process holds is what those commands make.
//!
//! A place is the middle of a shape, in inches from the left and the bottom edge of a US Letter page on its side. On an A4 page everything stands [`bpmn_shift`] further.

mod customer_complaint;
mod drafting;
mod employee_onboarding;
mod help_desk_ticket;
mod leave_request;
mod purchase_request;

use super::catalogue::bpmn_shift;
use super::words;
use crate::Session;
use crate::error::{Result, internal};
use crate::stencil::Units;
use diacraft_i18n::Lang;
use drafting::Drafting;

/// The processes, in the order File > New lists their templates.
static STARTERS: [&Starter; 5] =
    [&purchase_request::STARTER, &employee_onboarding::STARTER, &help_desk_ticket::STARTER, &leave_request::STARTER, &customer_complaint::STARTER];

/// A task is taller than a drop's 0.75 inch, so that a name of two lines stays clear of the marker in its corner. A gateway with no text is smaller than a drop's.
const TASK_SIZE: Option<(f64, f64)> = Some((1.0, 0.9));
const SMALL_GATEWAY: Option<(f64, f64)> = Some((0.5, 0.5));

const NOTHING: ElementRow = ElementRow { master: "", data: &[], size: None, title: "", text: "", at: (0.0, 0.0), attach: None };

// The kinds of element, each with its title.
const TASK: ElementRow = ElementRow { master: "bpmn.task", size: TASK_SIZE, ..NOTHING };
const USER_TASK: ElementRow = ElementRow { data: &[("BpmnTaskType", "User")], title: "User task", ..TASK };
const MANUAL_TASK: ElementRow = ElementRow { data: &[("BpmnTaskType", "Manual")], title: "Manual task", ..TASK };
const SEND_TASK: ElementRow = ElementRow { data: &[("BpmnTaskType", "Send")], title: "Send task", ..TASK };
const RECEIVE_TASK: ElementRow = ElementRow { data: &[("BpmnTaskType", "Receive")], title: "Receive task", ..TASK };
/// Exclusive, with no X marker, is what a drop gives.
const EXCLUSIVE_GATEWAY: ElementRow = ElementRow { master: "bpmn.gateway", title: "Exclusive gateway", ..NOTHING };
const PARALLEL: ElementRow = ElementRow { data: &[("BpmnGatewayType", "Parallel")], size: SMALL_GATEWAY, ..EXCLUSIVE_GATEWAY };
const PARALLEL_SPLIT: ElementRow = ElementRow { title: "Parallel gateway, split", ..PARALLEL };
const PARALLEL_JOIN: ElementRow = ElementRow { title: "Parallel gateway, join", ..PARALLEL };
const INCLUSIVE: ElementRow = ElementRow { data: &[("BpmnGatewayType", "Inclusive")], size: SMALL_GATEWAY, ..EXCLUSIVE_GATEWAY };
const INCLUSIVE_SPLIT: ElementRow = ElementRow { title: "Inclusive gateway, split", ..INCLUSIVE };
const INCLUSIVE_JOIN: ElementRow = ElementRow { title: "Inclusive gateway, join", ..INCLUSIVE };
const EVENT_GATEWAY: ElementRow =
    ElementRow { data: &[("BpmnExclusiveType", "Event")], size: SMALL_GATEWAY, title: "Event-based gateway", ..EXCLUSIVE_GATEWAY };
const START_EVENT: ElementRow = ElementRow { master: "bpmn.start-event", title: "Start event", ..NOTHING };
const MESSAGE_START: ElementRow = ElementRow { data: &[("BpmnTriggerOrResult", "Message")], title: "Message start event", ..START_EVENT };
const END_EVENT: ElementRow = ElementRow { master: "bpmn.end-event", title: "End event", ..NOTHING };
const TIMER_EVENT: ElementRow = ElementRow {
    master: "bpmn.intermediate-event",
    data: &[("BpmnTriggerOrResult", "Timer")],
    title: "Timer intermediate event, catching",
    ..NOTHING
};
/// It stands on the edge of its task, to which its row attaches it. Its type is chosen before its trigger, whose row is the type's.
const BOUNDARY_TIMER: ElementRow = ElementRow {
    data: &[("BpmnEventType", "Intermediate (Non-Interrupting)"), ("BpmnTriggerOrResult", "Timer")],
    title: "Timer on the edge of a task, which goes on",
    ..TIMER_EVENT
};
const DATA_OBJECT: ElementRow = ElementRow { master: "bpmn.data-object", title: "Data object", ..NOTHING };
const DATA_STORE: ElementRow = ElementRow { master: "bpmn.data-store", title: "Data store", ..NOTHING };

/// A finished process.
#[derive(Debug)]
pub(crate) struct Starter {
    /// The id of its template.
    pub(crate) id: &'static str,
    /// What the drawing shows, the description of its page.
    shows: &'static str,
    /// From the top one down.
    pools: &'static [PoolRow],
    /// In the order of their numbers, which start at 1.
    elements: &'static [ElementRow],
    flows: &'static [FlowRow],
}

/// A pool: its text, its bottom edge, and the text and the thickness of each lane from the top. A lane with no text has its text cleared.
#[derive(Clone, Copy, Debug)]
struct PoolRow {
    name: &'static str,
    bottom: f64,
    lanes: &'static [(&'static str, f64)],
}

/// An element: its master, the Shape Data it is given in this order, its size where that is not a drop's, its alternative text, its text, its middle and, for an event on a task, the number of
/// that element and the side of it that the event is attached to.
#[derive(Clone, Copy, Debug)]
struct ElementRow {
    master: &'static str,
    data: &'static [(&'static str, &'static str)],
    size: Option<(f64, f64)>,
    title: &'static str,
    text: &'static str,
    at: (f64, f64),
    attach: Option<(usize, &'static str)>,
}

/// A flow: its master, what it leaves and what it reaches, and its text.
#[derive(Clone, Copy, Debug)]
struct FlowRow {
    master: &'static str,
    from: End,
    to: End,
    text: &'static str,
}

/// What an end of a flow is glued to, and the number of the connection point there, from 0 in the master's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    /// The element of this number, from 1.
    Element(usize, u32),
    /// The frame of the pool at this place of the table, from 0.
    Pool(usize, u32),
}

/// The finished process of the built-in template `id`, if it is one.
pub(crate) fn starter_of(id: &str) -> Option<&'static Starter> {
    STARTERS.iter().copied().find(|starter| starter.id == id)
}

/// Draws `starter` on the first page of the empty drawing that `drawing` holds, a page of `units`: the pools, then the elements in the order of their numbers, then the flows, which
/// is the order of the page. The page is given the template's name as its title. Every text is in `lang` where its catalog has a row, else in English. `cmd` names the command in an
/// error.
pub(crate) fn draw(cmd: &str, drawing: &mut Session, starter: &Starter, units: Units, lang: Lang) -> Result<()> {
    let (page, name) = drawing
        .document()
        .and_then(|d| d.first_foreground_page())
        .map(|p| (p.id, p.name.to_string()))
        .ok_or_else(|| internal(cmd, "a new drawing without a page"))?;
    let mut drafting = Drafting::new(cmd, drawing, page, bpmn_shift(units), starter.id, lang);
    // A pool is dropped behind everything on the page, so the last of them is dropped first.
    let mut pools = starter.pools.iter().rev().map(|row| drafting.pool(row)).collect::<Result<Vec<_>>>()?;
    pools.reverse();
    let elements = starter.elements.iter().map(|row| drafting.element(row)).collect::<Result<Vec<_>>>()?;
    // Before the flows, so that they leave the events where they stay.
    for (row, id) in starter.elements.iter().zip(&elements) {
        if let Some(to) = row.attach {
            drafting.attach(*id, to, &elements)?;
        }
    }
    for row in starter.flows {
        drafting.flow(row, &pools, &elements)?;
    }
    let title = words::listed(lang, starter.id, &name).to_owned();
    if title != name {
        drafting.name_page(&title)?;
    }
    drafting.describe_page(&title, drafting.words(starter.shows))
}

/// An element of the kind `kind` with the text `text`, its middle at (`x`, `y`).
const fn placed(kind: ElementRow, text: &'static str, x: f64, y: f64) -> ElementRow {
    ElementRow { text, at: (x, y), ..kind }
}

/// A sequence flow between two elements, each named by its number and the point there.
const fn sequence(from: (usize, u32), to: (usize, u32), text: &'static str) -> FlowRow {
    FlowRow { master: "bpmn.sequence-flow", from: End::Element(from.0, from.1), to: End::Element(to.0, to.1), text }
}

const fn message(from: End, to: End, text: &'static str) -> FlowRow {
    FlowRow { master: "bpmn.message-flow", from, to, text }
}

/// A data association between two elements, named as those of [`sequence`]. It has no text.
const fn data(from: (usize, u32), to: (usize, u32)) -> FlowRow {
    FlowRow { master: "bpmn.data-association", from: End::Element(from.0, from.1), to: End::Element(to.0, to.1), text: "" }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/template/starters/tests.rs"]
mod tests;

//! What attaches a BPMN event to a task or a collapsed sub-process (`docs/commands/containers.md`): glue to a connection point of the
//! activity, of the event's pin or of its text handle. Both have a row among the connections of the page, and the cells that are glued name the point.
//!
//! The row of a pin is worked out from its formulas and is in no file ([`crate::formula_glue`]). The row of a handle is a `Connect` of the file ([`crate::handle_glue`]).

use crate::formula_glue::pin_point;
use crate::handle_glue::{HandleGlue, number_of_cell};
use crate::parts::part::Connect;
use crate::parts::shape::Shape;

/// The connection point of an activity that an event is glued to, as a row of the page's connections says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventGlue {
    /// The `ID` of the activity.
    pub to: u32,
    by: By,
}

/// What of the event is glued.
#[derive(Clone, Debug, PartialEq, Eq)]
enum By {
    /// Its pin, to the row of this number, from 1.
    Pin(u32),
    Handle(HandleGlue),
}

impl EventGlue {
    /// What the row says, when it is from the pin or the text handle of a shape and to a connection point.
    pub fn of_row(from_cell: &str, to: u32, to_cell: &str) -> Option<EventGlue> {
        let by = if is_pin(from_cell) { By::Pin(number_of_cell(to_cell)?) } else { By::Handle(HandleGlue::of_row(from_cell, to, to_cell)?) };
        Some(EventGlue { to, by })
    }

    /// [`EventGlue::of_row`] of a record of the drawing.
    pub fn of_connect(row: &Connect) -> Option<EventGlue> {
        match HandleGlue::of_connect(row) {
            Some(handle) => Some(EventGlue { to: row.to_sheet, by: By::Handle(handle) }),
            None => EventGlue::of_row(row.from_cell.as_deref()?, row.to_sheet, row.to_cell.as_deref()?),
        }
    }

    /// The number of the point's row, from 1, where the row says it.
    pub fn row(&self) -> Option<u32> {
        match &self.by {
            By::Pin(row) => Some(*row),
            By::Handle(handle) => handle.row(),
        }
    }

    /// Whether it is the pin of the event that is glued: its formulas say where the event stands.
    pub fn is_by_pin(&self) -> bool {
        matches!(self.by, By::Pin(_))
    }

    /// Whether the own cells of `event` name the point: both of its pin, or both of its handle. A row whose cells do not is no glue.
    pub fn holds(&self, event: &Shape) -> bool {
        match &self.by {
            By::Pin(row) => pin_point(event) == Some((self.to, *row)),
            By::Handle(handle) => handle.holds(event),
        }
    }
}

fn is_pin(cell: &str) -> bool {
    ["PinX", "PinY"].iter().any(|name| cell.eq_ignore_ascii_case(name))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/doc/src/event_glue/tests.rs"]
mod tests;

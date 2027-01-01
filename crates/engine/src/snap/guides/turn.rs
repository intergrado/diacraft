//! The Angle box and the Orientation list of the Size & Position window: a line guide turned about its pin (`docs/commands/page.md`, "Guides").

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, SheetRef, Value};

use super::{Found, find_guide};
use crate::draw::{Problem, Reader, angle_text, settle, tidy_angle, write_cells};

/// How near a turn, in radians, is the one asked for.
const SAME_TURN: f64 = 1.0e-9;

/// How a line guide is to lie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GuideTurn {
    /// `Angle` 0.
    Horizontal,
    /// `Angle` 90 degrees.
    Vertical,
    /// The guide stays as it is.
    Rotated,
    /// At this angle, in radians.
    To(f64),
}

/// Turns the line guide `id` to `to` about its pin. The shapes and the line ends held to it stay held: they go to the foot of the line square to it through the place where they were glued.
/// Rotated writes nothing. → whether it turned.
pub(crate) fn turn_guide(doc: &mut Document, page: u32, id: u32, to: GuideTurn) -> Result<bool, Problem> {
    let (path, found) = find_guide(doc, page, id)?;
    if matches!(found, Found::Point(_)) {
        return Err(Problem::bad(format!("guide {id} is a guide point: it has no angle")));
    }
    let angle = match to {
        GuideTurn::Horizontal => 0.0,
        GuideTurn::Vertical => std::f64::consts::FRAC_PI_2,
        GuideTurn::To(angle) => tidy_angle(angle),
        GuideTurn::Rotated => return Ok(false),
    };
    let sheet = SheetRef::Shape(path);
    {
        let reader = Reader::new(doc);
        let off = (reader.number(&sheet, "Angle") - angle).rem_euclid(std::f64::consts::TAU);
        if off <= SAME_TURN || std::f64::consts::TAU - off <= SAME_TURN {
            return Ok(false);
        }
        if reader.number(&sheet, "LockRotate") != 0.0 {
            return Err(Problem::failed(format!("guide {id} is locked against turning (`LockRotate`): clear the lock to turn it")));
        }
    }
    let before = doc.clone();
    let cell = Cell::constant(Value::from_text(&angle_text(angle))).with_unit("RAD");
    write_cells(doc, vec![(sheet, CellAddr::direct("Angle"), CellEdit::Cell(cell))])?;
    settle(doc, &before, page, &[id], &[])?;
    Ok(true)
}

/// Whether the line guide `id` is neither level nor upright.
pub(crate) fn is_slanted(doc: &Document, page: u32, id: u32) -> Result<bool, Problem> {
    find_guide(doc, page, id).map(|(_, found)| matches!(found, Found::Slanted(_)))
}

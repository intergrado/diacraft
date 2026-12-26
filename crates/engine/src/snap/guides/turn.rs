//! The Orientation list of the Size & Position window: a line guide turned about its pin (`docs/commands/page.md`, "Guides").

use std::collections::HashSet;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, SheetRef, Value};

use super::{Found, find_guide};
use crate::draw::{Problem, Reader, angle_text, settle, write_cells};
use crate::snap::{Axis, SnapPage};

/// How near a turn, in radians, is the one asked for.
const SAME_TURN: f64 = 1.0e-9;

/// The orientations the list offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Orientation {
    /// `Angle` 0.
    Horizontal,
    /// `Angle` 90 degrees.
    Vertical,
    /// The guide stays as it is.
    Rotated,
}

/// What [`turn_guide`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Turned {
    /// Whether the guide turned.
    pub turned: bool,
    /// How many shapes that were held to it were let go.
    pub released: usize,
}

/// Turns the line guide `id` to `to` about its pin. A guide that turns to the other axis lets the shapes held to it go where they stand, since what
/// holds them names the axis it had; a guide that keeps its axis (a half turn to none) keeps them. Rotated writes nothing.
pub(crate) fn turn_guide(doc: &mut Document, page: u32, id: u32, to: Orientation) -> Result<Turned, Problem> {
    let (path, found) = find_guide(doc, page, id)?;
    let Found::Line(line) = found else { return Err(Problem::bad(format!("guide {id} is a guide point: it has no orientation"))) };
    let (axis, angle) = match to {
        Orientation::Horizontal => (Axis::Y, 0.0),
        Orientation::Vertical => (Axis::X, std::f64::consts::FRAC_PI_2),
        Orientation::Rotated => return Ok(Turned::default()),
    };
    let sheet = SheetRef::Shape(path);
    {
        let reader = Reader::new(doc);
        let off = (reader.number(&sheet, "Angle") - angle).rem_euclid(std::f64::consts::TAU);
        if off <= SAME_TURN || std::f64::consts::TAU - off <= SAME_TURN {
            return Ok(Turned::default());
        }
        if reader.number(&sheet, "LockRotate") != 0.0 {
            return Err(Problem::failed(format!("guide {id} is locked against turning (`LockRotate`): clear the lock to turn it")));
        }
    }
    let before = doc.clone();
    let released = if line.axis == axis { 0 } else { release_held(doc, page, id)? };
    let cell = Cell::constant(Value::from_text(&angle_text(angle))).with_unit("RAD");
    write_cells(doc, vec![(sheet, CellAddr::direct("Angle"), CellEdit::Cell(cell))])?;
    settle(doc, &before, page, &[id], &[])?;
    Ok(Turned { turned: true, released })
}

/// Lets the shapes held to the guide `id` go where they stand, and no other guide: one that follows it by its pin keeps its formula. → how many.
fn release_held(doc: &mut Document, page: u32, id: u32) -> Result<usize, Problem> {
    let snap = SnapPage::read(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let guides: HashSet<u32> =
        snap.guides.iter().map(|g| g.id).chain(snap.points.iter().map(|p| p.id)).chain(snap.slanted.iter().map(|g| g.id)).collect();
    Ok(crate::snap::hold::release_holders(doc, page, &HashSet::from([id]), &guides)?.1)
}

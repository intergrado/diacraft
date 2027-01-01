//! What became of a shape from before a command to after it.

use std::sync::Arc;

use diacraft_engine::doc::Shape;

use super::frame::Frame;
use crate::edit::geom::P;

/// Two lengths, in inches, or two angles that differ by less are one.
pub(super) const SAME: f64 = 1.0e-6;

/// What became of one shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Change {
    None,
    /// It moved, and stood this many inches from where it is.
    Moved(P),
    Redrawn,
}

impl Change {
    /// What became of a shape that stood in `from` and stands in `to`.
    pub(super) fn of(from: &Frame, to: &Frame, was: &Shape, is: &Shape) -> Change {
        let back = (from.pin.0 - to.pin.0, from.pin.1 - to.pin.1);
        let stays = back.0.abs() < SAME && back.1.abs() < SAME;
        let same_form = from.form.iter().zip(&to.form).all(|(a, b)| (a - b).abs() < SAME);
        match (stays, same_form) {
            (_, false) => Change::Redrawn,
            (true, true) if to.is_line && another_path(was, is) => Change::Redrawn,
            (true, true) => Change::None,
            (false, true) => Change::Moved(back),
        }
    }
}

/// Whether the rows of the two shapes' own geometry differ: a connector may be laid anew between the same two ends.
fn another_path(was: &Shape, is: &Shape) -> bool {
    let paths = |shape: &Shape| shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").cloned().collect::<Vec<_>>();
    !Arc::ptr_eq(&was.sheet, &is.sheet) && paths(was) != paths(is)
}

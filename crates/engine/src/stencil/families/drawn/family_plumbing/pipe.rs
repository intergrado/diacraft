//! The pipe: a one-dimensional figure, the rectangle between its ends, as thick as its outside diameter.

use crate::stencil::look::{ConnectorLook, Flag, LineEnd};
use crate::stencil::{Outline, PathSpec, Point, Seg, fh, fw, pt};

use super::path::formula;
use super::sizes;

/// The length of a pipe dropped from the stencil, in inches: 24 inches, or 600 mm.
pub(super) const US_LENGTH: f64 = 24.0;
pub(super) const METRIC_LENGTH: f64 = 600.0 / 25.4;

/// The outside of the pipe, a filled rectangle.
static RECTANGLE: [Seg; 5] =
    [Seg::Move(fw(0.0), fh(0.0)), Seg::Line(fw(1.0), fh(0.0)), Seg::Line(fw(1.0), fh(1.0)), Seg::Line(fw(0.0), fh(1.0)), Seg::Line(fw(0.0), fh(0.0))];

static PATHS: [PathSpec; 1] = [PathSpec { fill: true, segs: &RECTANGLE, no_show: Flag::Off, no_line: Flag::Off }];

/// Its two ends, the outlet at the end of the line and the inlet at its begin.
pub(super) const POINTS: [Point; 2] = [pt(1.0, 0.5, 1.0, 0.0), pt(0.0, 0.5, -1.0, 0.0)];

/// The outline of the master: no line ends and no route.
pub(super) const OUTLINE: Outline = Outline::Fixed1D { look: ConnectorLook::plain(LineEnd::None, LineEnd::None), paths: &PATHS };

/// The measures of a pipe, as `User` rows.
pub(super) fn measures() -> Vec<(&'static str, String)> {
    vec![("D", sizes::read("D", "N"))]
}

/// The cells of the pipe's thickness: its outside diameter, which no handle and no drop changes.
pub(super) fn thickness(unit: &'static str) -> diacraft_doc::Cell {
    formula("GUARD(User.D)", unit)
}

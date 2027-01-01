//! How the page paints the shape whose geometry is read (`diacraft_render`'s `Looks` and `Frame::enter`): what its `LinePattern`, `FillPattern` and `DisplayMode` say, the same cells read the same way.

use super::Ink;

/// How the page paints the shape whose geometry is read (`diacraft_render`'s `Looks` and `Frame::enter`): what its `LinePattern`, `FillPattern` and `DisplayMode` say, the same cells read the
/// same way.
#[derive(Clone, Copy)]
pub(super) struct Look {
    /// `LinePattern` is not 0: the shape has a line (a missing cell reads 0).
    pub(super) line: bool,
    /// `FillPattern` is 0: no path of the shape is filled, whatever its section says (`SectionFlags::paint`).
    pub(super) fill_none: bool,
    /// The fill is wholly clear: it paints nothing, though a click inside the path still finds the shape.
    pub(super) fill_clear: bool,
    /// `DisplayMode` is not 0 (a missing cell reads 2): the shape's own geometry is drawn, behind its members at 1 and in front of them at 2.
    pub(super) shown: bool,
    /// The shape's fill shows on white paper ([`fill_shows`](crate::edit::scene::fill_shows)). Read for a tile alone: `true` in any other reading, where it is taken that it does.
    pub(super) colour: bool,
    /// The radius that rounds the corners of the shape's straight runs (`Rounding`), in drawing units. Read for the pointer alone.
    pub(super) rounding: f64,
}

impl Look {
    /// The look of a read that asks where the geometry is, and nothing of how it is painted.
    pub(super) const PLACES: Look = Look { line: true, fill_none: false, fill_clear: false, shown: true, colour: true, rounding: 0.0 };

    /// What the page puts on the paths of a section that may be filled (`fill`) and stroked (`stroke`).
    pub(super) fn ink(self, fill: bool, stroke: bool) -> Ink {
        Ink { line: self.shown && stroke && self.line, colour: self.shown && fill && self.colour }
    }
}

//! One subpath of a custom shape's outline.

use super::RowOut;

/// One subpath of an outline, which becomes a `Geometry` section.
pub(super) struct Subpath {
    pub(super) rows: Vec<RowOut>,
    pub(super) no_fill: bool,
    pub(super) no_line: bool,
    /// Filled, and in a set that lies whole on one filled before it: its cells say no fill, though the row of the faces paints it.
    pub(super) is_covered: bool,
    /// What tells its set of subpaths from the others of the outline, which come one after the other.
    pub(super) set: usize,
    /// The shade, in per cent, that a letter of the path gives the set, or that its fill mode gives a path of the preset gallery.
    pub(super) shade: Option<i8>,
}

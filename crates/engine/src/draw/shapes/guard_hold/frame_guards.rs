//! Which cells of a shape's frame a `GUARD` keeps, read once for a window.

use diacraft_doc::{Document, Resolver, SheetRef};

use super::kept_by;

/// Which cells of a shape's frame a `GUARD` keeps, for a window that shows what a drag will leave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameGuards {
    pub width: bool,
    pub height: bool,
    pub angle: bool,
}

impl FrameGuards {
    /// The guards of the shape at `sheet`.
    pub fn of(doc: &Document, resolver: &Resolver<'_>, sheet: &SheetRef) -> FrameGuards {
        let kept = |name| kept_by(doc, resolver, sheet, name);
        FrameGuards { width: kept("Width"), height: kept("Height"), angle: kept("Angle") }
    }
}

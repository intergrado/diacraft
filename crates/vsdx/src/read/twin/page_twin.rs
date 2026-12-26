//! The drawing's own page beside a page that is read back shape by shape.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList};
use diacraft_sheetxml::model::HeldShapes;
use diacraft_sheetxml::{SheetReader, UnitsMet};

use crate::limits::RUN_SHAPES;

/// The drawing's own page beside a page that is read back shape by shape: **the read holds one run of the page's shapes, and what the page says otherwise, and never the page a second time**. No
/// charge moves by it (`SheetReader::hold_twins`).
pub(in crate::read) struct PageTwin<'p> {
    held: HeldShapes<'p>,
    /// Where the run begins that is being read: the shapes before it are the drawing's own wherever the two are equal.
    from: usize,
    /// The units that the reader had met when the run began.
    since: UnitsMet,
}

impl<'p> PageTwin<'p> {
    /// The drawing's shapes `held` beside a page of which nothing is read yet, by a reader that has met `since`.
    pub(super) fn new(held: &'p ShapeList, since: UnitsMet) -> PageTwin<'p> {
        PageTwin { held: HeldShapes::new(held), from: 0, since }
    }

    /// Puts the drawing's own shapes in the place of the equal ones of the last run of `shapes`, the shapes of the page that `sheets` has read so far, once the run is whole.
    pub(in crate::read) fn hold_run(&mut self, sheets: &mut SheetReader, shapes: &mut [Arc<Shape>]) {
        let read = shapes.len();
        let Some(run) = shapes.get_mut(self.from..).filter(|run| run.len() >= RUN_SHAPES) else { return };
        let twins = self.held.hold_run(run, self.from);
        sheets.hold_twins(self.since, &twins);
        self.from = read;
        self.since = sheets.units_met();
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/read/twin/page_twin/tests.rs"]
mod tests;

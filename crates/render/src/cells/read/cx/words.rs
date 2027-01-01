//! What this reading asks `calc` of the colour of words on a theme of DiaCraft's own.

use diacraft_calc::{PageWords, Rgb, WordsCells};
use diacraft_doc::{CellAddr, Reading, ShapeRef, SheetRef};

use super::{BIG, Cx};

impl Cx<'_, '_> {
    /// A number for comparing placements, with saved infinities excluded.
    pub(crate) fn finite_num_at(&self, at: &SheetRef, addr: &CellAddr) -> Option<f64> {
        let n = self.num_at(at, addr, f64::NAN);
        let saved_infinity = n.abs() == BIG
            && self
                .res
                .resolve_or_root(at, addr)
                .and_then(|found| found.value.cell?.value.as_ref())
                .is_some_and(|value| matches!(value.reading(), Reading::Infinite { .. }));
        (n.is_finite() && !saved_infinity).then_some(n)
    }

    /// The colours that words may take which lie on other shapes of the page `page`, where it selects a theme of DiaCraft's.
    pub(crate) fn page_words(&self, page: &SheetRef) -> Option<PageWords> {
        self.ev.borrow_mut().page_words(page)
    }

    /// The cells that give the words of `at` the colour `shown`, or the one of their cell, by the theme's lists alone (`Evaluator::words_cells`).
    pub(crate) fn words_cells(&self, at: &SheetRef, shown: Option<Rgb>) -> Option<WordsCells> {
        self.ev.borrow_mut().words_cells(at, shown)
    }

    /// The lists and the containers that hold the shape at `at` (`Evaluator::holders`).
    pub(crate) fn holders(&self, at: &SheetRef) -> Vec<ShapeRef> {
        self.ev.borrow_mut().holders(at)
    }
}

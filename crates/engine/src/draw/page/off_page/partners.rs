//! Which shape is the other one of a pair, for a step that asks it of several shapes of one drawing.

use diacraft_doc::{CellAddr, Document, FormulaSlot, Shape, ShapeRef, SheetRef};

use super::partner::Partner;
use super::reference_rows::{ReferenceRows, asks_to_follow};
use super::twin::named_by;
use super::unique_ids::UniqueIds;
use crate::draw::page_index;
use crate::draw::worked::Worked;

/// The pairs of one drawing. Each question is a look-up by page and `ID`, or by unique id through one index of the drawing, which is made for the first shape that needs it.
pub(super) struct Partners<'a, 'w> {
    doc: &'a Document,
    worked: &'w Worked<'a>,
    ids: Option<UniqueIds>,
}

impl<'a, 'w> Partners<'a, 'w> {
    /// The pairs of the drawing that `worked` reads.
    pub(super) fn new(worked: &'w Worked<'a>) -> Partners<'a, 'w> {
        Partners { doc: worked.document(), worked, ids: None }
    }

    /// The shape whose text follows that of the shape at `at` on page `page`, which was edited. Two shapes are a pair only while each names the other, by DiaCraft's own rows first. A pair of
    /// the other form follows only an edit of a shape whose `TheText` cell asks for it.
    pub(super) fn of_edited(&mut self, page: u32, at: &ShapeRef) -> Option<Partner> {
        crate::tally::draw::twin_looked_up();
        let shape = self.doc.shape(at)?;
        self.by_twin_rows(page, shape).or_else(|| self.by_reference_rows(page, shape).filter(|_| self.asks(at)))
    }

    /// The other shape of the pair that the shape at `at` on page `page`, which goes to another place, is in, whichever of the two asks for the text to follow.
    pub(super) fn of_moved(&mut self, page: u32, at: &ShapeRef) -> Option<Partner> {
        crate::tally::draw::twin_looked_up();
        let shape = self.doc.shape(at)?;
        self.by_twin_rows(page, shape).or_else(|| self.by_reference_rows(page, shape).filter(|other| self.asks(at) || self.asks(&other.at)))
    }

    /// The pair that the rows `User.DiaCraftTwin` of the two make.
    fn by_twin_rows(&self, page: u32, shape: &Shape) -> Option<Partner> {
        let named = named_by(shape).filter(|named| *named != (page, shape.id))?;
        let (other, held) = self.find(named)?;
        (named_by(held)? == (page, shape.id)).then_some(other)
    }

    /// The pair that the three rows of each of the two make: each holds its own unique id, the other's and that of the other's page. `None` for a shape whose other one is in a pair by
    /// `User.DiaCraftTwin`, which counts before this one.
    fn by_reference_rows(&mut self, page: u32, shape: &Shape) -> Option<Partner> {
        let rows = ReferenceRows::of(shape)?;
        let ids = self.ids.get_or_insert_with(|| UniqueIds::of(self.doc));
        let named = ids.shape(rows.other)?;
        if ids.shape(rows.own)? != (page, shape.id) || named == (page, shape.id) || !ids.is_page(named.0, rows.page) {
            return None;
        }
        let (other, held) = self.find(named)?;
        let back = ReferenceRows::of(held)?;
        let ids = self.ids.as_ref()?;
        let names_back = back.own.eq_ignore_ascii_case(rows.other) && back.other.eq_ignore_ascii_case(rows.own) && ids.is_page(page, back.page);
        (names_back && self.by_twin_rows(other.page, held).is_none()).then_some(other)
    }

    /// The shape with the `ID` and on the page that `key` names, page first.
    fn find(&self, key: (u32, u32)) -> Option<(Partner, &'a Shape)> {
        let at = page_index::find_shape(self.doc, key.0, key.1)?;
        let shape = self.doc.shape(&at)?;
        Some((Partner { page: key.0, id: key.1, at }, shape))
    }

    /// Whether the `TheText` cell of the shape at `at`, its own or its master's, holds the call that brings the other text into step.
    fn asks(&self, at: &ShapeRef) -> bool {
        let found = self.worked.resolver().resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct("TheText"));
        found.and_then(|found| found.formula.cell).is_some_and(|cell| match &cell.formula {
            FormulaSlot::Local(formula) => formula.ast.as_ref().is_ok_and(asks_to_follow),
            _ => false,
        })
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/off_page/partners/tests.rs"]
mod tests;

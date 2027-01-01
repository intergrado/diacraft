//! The numbers that the rows of one path are written with.

use std::rc::Rc;

use diacraft_doc::Section;
use diacraft_sort::SharedSort as _;

/// The rows of one `Geometry` section by the numbers they have, and with it the numbers they are given: 1, 2, 3 and on in the order they are drawn in, which is the order of the numbers they have.
///
/// A path that takes rows of its master's has only the rows that the master has not for its own: they are numbered on from the master's last. A row marked as deleted that deletes nothing comes
/// after every row that is drawn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct RowNumbers {
    /// The rows of the master's path.
    below: Option<Rc<RowNumbers>>,
    /// The rows that are drawn, rising.
    drawn: Vec<u32>,
    /// The rows marked as deleted, rising.
    marks: Vec<u32>,
}

impl RowNumbers {
    /// The rows that `section` holds itself. `None` where a row has no number or two have one: nobody can tell then which of them a number names.
    pub(super) fn of(section: &Section) -> Option<RowNumbers> {
        let mut rows = RowNumbers::default();
        for row in section.rows.iter() {
            let list = if row.del { &mut rows.marks } else { &mut rows.drawn };
            list.push(row.ix?);
        }
        rows.drawn.shared_sort();
        rows.marks.shared_sort();
        let once = |list: &[u32]| list.iter().zip(list.iter().skip(1)).all(|(a, b)| a < b);
        let apart = !rows.marks.iter().any(|ix| rows.drawn.binary_search(ix).is_ok());
        (once(&rows.drawn) && once(&rows.marks) && apart).then_some(rows)
    }

    /// `self`, the rows that a path on a page holds itself, as they stand over the rows `below` of its master's path. `None` where one of its own rows would stand before a row of the master's: the
    /// master's rows are to be counted without a gap, and that row has no number there.
    pub(super) fn over(self, below: &Rc<RowNumbers>) -> Option<RowNumbers> {
        let new = |ix: &u32| below.drawn.binary_search(ix).is_err();
        let (drawn, marks) = (keep(&self.drawn, new), keep(&self.marks, new));
        let last = below.drawn.last().copied();
        let after = drawn.first().is_none_or(|first| last.is_none_or(|last| *first > last));
        after.then(|| RowNumbers { below: Some(Rc::clone(below)), drawn, marks })
    }

    /// Whether the rows that are drawn have the numbers they are to have.
    pub(super) fn are_right(&self) -> bool {
        self.below.as_ref().is_none_or(|below| below.are_right()) && self.drawn.iter().all(|ix| self.after(*ix) == Some(*ix))
    }

    /// The number that the row `ix` is given. `None` for a number that no row has: what names it goes on naming it.
    pub(super) fn after(&self, ix: u32) -> Option<u32> {
        let below = self.below.as_deref().map_or(&[][..], |below| &below.drawn);
        let place = |list: &[u32], before: usize| list.binary_search(&ix).ok()?.checked_add(before);
        let own = below.len();
        let at = place(below, 0).or_else(|| place(&self.drawn, own)).or_else(|| place(&self.marks, own.checked_add(self.drawn.len())?))?;
        u32::try_from(at).ok()?.checked_add(1)
    }
}

/// The numbers of `list` that `wanted` says.
fn keep(list: &[u32], wanted: impl Fn(&u32) -> bool) -> Vec<u32> {
    list.iter().filter(|ix| wanted(ix)).copied().collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/pages/path_rows/row_numbers/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/vsdx/src/pages/path_rows/row_numbers/kani_proofs.rs"]
mod kani_proofs;

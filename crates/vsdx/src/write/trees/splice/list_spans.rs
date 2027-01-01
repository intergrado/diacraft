//! Where a list of a page or master part and its rows stand in the bytes of the part, and the list written again.

use std::ops::Range;

use diacraft_container::xml::Step;
use diacraft_opc::xml::{El, Node, XmlLimits, parse_with};

use super::Rows;
use super::splice_out::SpliceOut;
use super::tags::Tags;
use crate::ns::Scope;
use crate::passthrough::is_blank;
use crate::write::trees::build::{one_tree, tally};
use crate::write::trees::part_row::PartRow;
use crate::write::trees::part_walk::{PartWalk, fault};
use crate::write::trees::patch::match_items;
use crate::write::{R, WriteError};

/// Where a list of the part (`Shapes`, `Connects`) and its rows stand in the bytes of the part.
///
/// A child that the reader does not model as a row is no row here either: it belongs to what stands between two rows, as a trailer of the row before it (`patch_list`).
pub(super) struct ListSpans {
    pub(super) tags: Tags,
    rows: Vec<RowSpan>,
    /// The rows that the open of the file dropped, each with the white space before it. They are none of the model's, and are not written again.
    dropped: Vec<Range<usize>>,
    /// Whether each row is the one that the model has at its place.
    fits: bool,
}

/// Where a row stands.
struct RowSpan {
    /// Where the white space directly before the row begins: the row's own start when there is none.
    blank: usize,
    start: usize,
    end: usize,
}

impl ListSpans {
    /// Reads the list that `walk` just entered to its end: its start tag `head` stands at `start`, `outer` is the scope around it, and `base` are the rows that the part was read into. `is_dropped`
    /// says of a row, inside which its scope is, that the open of the file dropped it.
    pub(super) fn read<T: PartRow>(
        walk: &mut PartWalk<'_>,
        outer: &Scope,
        head: El,
        start: Range<usize>,
        base: &[&T],
        is_dropped: &dyn Fn(&El, &Scope) -> bool,
    ) -> R<ListSpans> {
        let scope = outer.enter(&head);
        let end = start.end..start.end;
        let mut list = ListSpans { tags: Tags { head, start, end }, rows: Vec::new(), dropped: Vec::new(), fits: true };
        let mut blank: Option<usize> = None;
        while let Some((step, place)) = walk.next(|_, _| false)? {
            let before = blank.take();
            match step {
                Step::Whole(Node::El(el)) if is_dropped(&el, &scope.enter(&el)) => list.dropped.push(before.unwrap_or(place.start)..place.end),
                Step::Whole(Node::El(el)) if T::modelled(&el, &scope.enter(&el)) => {
                    list.fits &= base.get(list.rows.len()).is_some_and(|row| T::is_it(&el, row));
                    list.rows.push(RowSpan { blank: before.unwrap_or(place.start), start: place.start, end: place.end });
                }
                Step::Whole(Node::Text(text)) if is_blank(&text) => blank = Some(place.start),
                Step::Leave => {
                    list.tags.end = place;
                    break;
                }
                Step::Whole(_) | Step::Enter(_) => {}
            }
        }
        Ok(list)
    }

    /// Writes the list from the rows it had to the rows it has, in the order of these: a row that is equal in both is its bytes, one that differs is patched on its own, and one that is new follows
    /// the row before it, ahead of what stood behind that row. A row that is gone takes the white space before it along, and what stood behind it stays with the row before it. `outer` is the scope
    /// around the list. Rows that are written `anew` are all new.
    pub(super) fn splice<T: PartRow>(&self, out: &mut SpliceOut<'_>, outer: &Scope, rows: &Rows<'_, T>) -> R<()> {
        let (base, now) = (rows.base.as_slice(), rows.now.as_slice());
        if !self.fits || self.rows.len() != base.len() {
            return Err(WriteError::Mismatch("a part does not hold the items the model was read from"));
        }
        let scope = outer.enter(&self.tags.head);
        let (matched, stays) =
            if rows.anew { (vec![None; now.len()], vec![false; base.len()]) } else { match_items::<T, T::Key>(base, now, &T::key) };
        out.open(&self.tags, "", !now.is_empty())?;
        self.copy_behind(0, &stays, out)?;
        // The place of the row after the one written last: what stands behind that one waits for the new rows that follow it.
        let mut waiting: Option<usize> = None;
        for (row, at) in now.iter().zip(matched) {
            let Some(at) = at else {
                out.put(&one_tree(0, || row.made(self.tags.head.prefix()))?)?;
                continue;
            };
            if let Some(next) = waiting.replace(at.saturating_add(1)) {
                self.copy_behind(next, &stays, out)?;
            }
            let (Some(span), Some(was)) = (self.rows.get(at), base.get(at)) else {
                return Err(WriteError::Mismatch("an item of the model has no element"));
            };
            let place = span.start..span.end;
            if std::ptr::eq(*was, *row) || **was == **row {
                out.copy(place)?;
            } else {
                let mut el = parse_with(out.held(place.clone())?, &XmlLimits::default()).map_err(|error| fault(out.part(), error))?;
                let within = scope.enter(&el);
                let held = tally(&el.children).0.saturating_add(el.attrs.len()).saturating_add(1);
                out.put_changed(place, &mut el, |el| one_tree(held, || T::patch(el, &within, was, row)))?;
            }
        }
        if let Some(next) = waiting {
            self.copy_behind(next, &stays, out)?;
        }
        out.close(&self.tags, !now.is_empty())
    }

    /// Copies what stands behind the row before the place `next` (the start of the list for 0) up to the next row that `stays`: the rows between them are gone, each with the white space before it.
    fn copy_behind(&self, next: usize, stays: &[bool], out: &mut SpliceOut<'_>) -> R<()> {
        let mut from = next.checked_sub(1).and_then(|at| self.rows.get(at)).map_or(self.tags.start.end, |row| row.end);
        for (row, stays) in self.rows.iter().zip(stays).skip(next) {
            if *stays {
                return self.copy_undropped(from..row.start, out);
            }
            self.copy_undropped(from..row.blank, out)?;
            from = row.end;
        }
        self.copy_undropped(from..self.tags.end.start, out)
    }

    /// Copies what stands at `place`, between two rows, but for the rows that the open of the file dropped.
    fn copy_undropped(&self, place: Range<usize>, out: &mut SpliceOut<'_>) -> R<()> {
        let mut from = place.start;
        let first = self.dropped.partition_point(|row| row.start < place.start);
        for row in self.dropped.iter().skip(first).take_while(|row| row.end <= place.end) {
            out.copy(from..row.start)?;
            from = row.end;
        }
        out.copy(from..place.end)
    }
}

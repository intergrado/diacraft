//! The points of a drawing that has just been read, numbered from 0 with no gap, where its format names a point by the number of its row in its list of
//! connections and by its place among the rows in a formula. **Opening is no edit**: this is part of the drawing as it is read.
//!
//! The rows of a shape with a gap become rows of its own at their new numbers, and what the page's list names a point by the number of its row follows: the
//! part numbers and the cells `Connections.Row_<n>.X`. A formula is left as the file writes it: `Connections.X<n>` means the n-th row in the order of the numbers, which is
//! the row at `n - 1` afterwards. A number that named no row names none.
//!
//! **Cost**: one walk of the shapes of each page, and one read of the connection rows of each shape that has any, of at most `MAX_CROSSING_POINT_ROWS` rows in all; a shape
//! past them keeps its numbers.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Connect, Connects, Document, Owner, SectionKey, ShapeRef, SheetRef};

use super::local::ELEMENT;
use super::numbers::{Numbering, lay_out, take_moved};
use crate::draw::conn_refs::{index_of, part_of};
use crate::draw::reroute::MAX_CROSSING_POINT_ROWS;
use crate::draw::sheet_follow::each_shape;
use crate::draw::{Reader, page_mut};

/// The shapes of a drawing whose numbers have a gap, page by page.
pub(crate) struct Gaps(Vec<(u32, Vec<Gapped>)>);

/// A shape whose numbers have a gap, and the numbering that closes it.
struct Gapped {
    at: ShapeRef,
    id: u32,
    numbering: Numbering,
}

impl Gaps {
    /// Whether no shape has a gap.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Numbers the points of these shapes of `doc` from 0 with no gap. A shape that cannot take its rows keeps its numbers.
    pub(crate) fn close(self, doc: &mut Document) {
        for (page, shapes) in self.0 {
            let mut numbered = HashMap::new();
            for shape in shapes {
                if take_moved(doc, &shape.at, &shape.numbering.moves()).and_then(|()| lay_out(doc, &shape.at, &shape.numbering, &[], None)).is_ok() {
                    numbered.insert(shape.id, shape.numbering);
                }
            }
            follow_list(doc, page, &numbered);
        }
    }
}

/// The shapes of every page of `doc` whose points are not numbered 0, 1, 2 and so on.
pub(crate) fn find(doc: &Document) -> Gaps {
    let reader = Reader::new(doc);
    let mut left = MAX_CROSSING_POINT_ROWS;
    let pages = doc.pages.iter().map(|page| (page.id, gapped(doc, &reader, page.id, &mut left)));
    Gaps(pages.filter(|(_, shapes)| !shapes.is_empty()).collect())
}

/// The shapes of page `page` with a gap, while there are rows left to read.
fn gapped(doc: &Document, reader: &Reader<'_>, page: u32, left: &mut usize) -> Vec<Gapped> {
    let mut out = Vec::new();
    let Some(found) = doc.page(page) else { return out };
    let key = SectionKey::new(ELEMENT, None);
    each_shape(&found.shapes, |path, shape| {
        let at = ShapeRef { owner: Owner::Page(page), path: path.to_vec() };
        let held = reader.resolver().rows_held(&SheetRef::Shape(at.clone()), &key).unwrap_or(0);
        let Some(rest) = left.checked_sub(held).filter(|_| held > 0) else { return };
        *left = rest;
        if let Some(numbering) = Numbering::of(reader, &at).filter(|numbering| !numbering.moves().is_empty()) {
            out.push(Gapped { at, id: shape.id, numbering });
        }
    });
    out
}

/// The page's list names the points of the shapes in `numbered` at the numbers they have now.
fn follow_list(doc: &mut Document, page: u32, numbered: &HashMap<u32, Numbering>) {
    let Some(found) = page_mut(doc, page) else { return };
    let rows: Vec<Connect> = found
        .connects
        .iter()
        .map(|row| {
            let mut row = row.clone();
            if let Some(numbering) = numbered.get(&row.to_sheet) {
                follow_side(numbering, &mut row.to_part, &mut row.to_cell);
            }
            if let Some(numbering) = numbered.get(&row.from_sheet) {
                follow_side(numbering, &mut row.from_part, &mut row.from_cell);
            }
            row
        })
        .collect();
    if found.connects.iter().ne(rows.iter()) {
        found.connects = Connects::from_vec(rows);
    }
}

/// One side of a row of the list, which names a point by its part number or by a cell `Connections.Row_<n>.X`: both say the number of the row.
fn follow_side(numbering: &Numbering, part: &mut Option<u32>, cell: &mut Option<Arc<str>>) {
    if let Some(index) = part.and_then(index_of) {
        *part = part_of(renumbered(numbering, index)).or(*part);
    }
    let named = cell.as_deref().and_then(|cell| cell.strip_prefix("Connections.Row_")?.split_once('.'));
    if let Some((Ok(index), rest)) = named.map(|(number, rest)| (number.parse(), rest)) {
        *cell = Some(Arc::from(format!("Connections.Row_{}.{rest}", renumbered(numbering, index))));
    }
}

/// The number that the file's number `index` stands for now. A number in a gap names no row, and must go on naming none: the row that takes it is another.
fn renumbered(numbering: &Numbering, index: u32) -> u32 {
    let gap = || if index < numbering.count() { numbering.count().saturating_add(index) } else { index };
    numbering.number(index).unwrap_or_else(gap)
}

//! The rows of a path as a file is given them: 1, 2, 3 and on, without a gap.
//!
//! A row of a `Geometry` section has a number, and DiaCraft draws the rows in the order of their numbers, whatever they are. The program that opens a VSDX file counts them from 1:
//! it shows nothing of a path whose first row is numbered 0, and draws one with a gap askew. So each path is written with its rows
//! numbered on from 1, in the order they are drawn in, and every formula that names a row by its number names it by the new one ([`references`]).
//!
//! **A master and its shapes go together.** A shape on a page takes the rows of its master's path by their numbers, holds only the ones that differ, and marks one that it does not show as deleted. A gap
//! in its own rows says that the row is the master's, and is none. So the rows of the master are numbered, and its shapes' rows get the numbers of the master's; a row that only the shape has is numbered on
//! from the master's last.
//!
//! **Where nobody can tell, a path stays as it is**: one with two rows of one number or a row with none, one of a shape whose master is not there, and one of a master where a shape has a row of its own
//! between two of the master's, with every shape of that master.
//!
//! **What the file saved into holds stands**: a path with the numbers it has there keeps them, whoever wrote it. The drawing that a person works on keeps the numbers it was read with after a Save As,
//! while the file has the new ones; the next save numbers the drawing in the same way, so a path that nobody changed is the file's.
//!
//! **The work is counted.** A path in order costs one look at each row, and formulas are read only when a path gets other numbers. A drawing gets [`MOST_LOOKS`] looks, and one that would pass them is
//! written as it is, never with a part of the change.

mod looks;
mod references;
mod renumbered;
mod row_numbers;
mod walk;

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{Document, Section, SectionKey, ShapeRef, units_are_ours_to_state};

use crate::pages::place::{Place, sheet_mut};
use crate::write::WriteOptions;

use row_numbers::RowNumbers;
use walk::Walk;

/// The name of the section that holds the rows of a path.
const PATH: &str = "Geometry";

/// The most rows and formulas that are looked at for one save, with one look more for each few bytes of a formula.
const MOST_LOOKS: usize = 20_000_000;

/// A path that is written with other numbers.
struct Given {
    place: Place,
    numbers: Rc<RowNumbers>,
}

/// A path: the shape that holds it, and the number of its section.
type PathAt = (ShapeRef, u32);

/// The drawing `doc` with the rows of each path numbered 1, 2, 3 and on and the formulas that name them, or `None` when every path has the numbers it is written with (the common case, which copies
/// nothing). `held` is the drawing the file reads as, for a save into it.
pub(crate) fn path_rows(doc: &Document, held: Option<&Document>) -> Option<Document> {
    path_rows_within(doc, held, MOST_LOOKS)
}

/// [`path_rows`] with `most` looks.
fn path_rows_within(doc: &Document, held: Option<&Document>, most: usize) -> Option<Document> {
    let (renumbered, looks) = Walk::of(doc, held, most).settled()?;
    // A shape on a page is found by the number of its page: where two pages have one, nobody can tell whose master a shape's is.
    let mut seen = HashSet::new();
    if !doc.pages.iter().all(|page| seen.insert(page.id)) {
        return None;
    }
    let formulas = references::followed(doc, &renumbered, &looks)?;
    let mut out = doc.clone();
    // The formulas go first: a formula in a row that gets another number is found by the number it has.
    references::write(&mut out, formulas);
    for ((_, ix), given) in &renumbered.paths {
        // The walk found the path in the drawing this is a copy of.
        if let Some(section) = sheet_mut(&mut out, &given.place).and_then(|sheet| sheet.section_mut(&path_key(*ix)).ok()) {
            number(section, &given.numbers);
        }
    }
    Some(out)
}

/// [`path_rows`] for a caller that asks for the drawing before it has it written with `options`, so that it compares the file with the drawing that was written. With no `held` the file is written from
/// the drawing alone, and the unchanged drawing of another program keeps what its file had.
pub fn paths_in_order(doc: &Document, held: Option<&Document>, options: &WriteOptions) -> Option<Document> {
    let as_it_was_read = held.is_none() && options.content_unchanged && !units_are_ours_to_state(doc);
    if as_it_was_read { None } else { path_rows(doc, held) }
}

/// Gives the rows of `section` the numbers `numbers`, and puts them in their order.
fn number(section: &mut Section, numbers: &RowNumbers) {
    for row in section.rows.iter_mut() {
        if let Some(new) = row.ix.and_then(|ix| numbers.after(ix)).filter(|new| row.ix != Some(*new)) {
            Arc::make_mut(row).ix = Some(new);
        }
    }
    section.sort_rows_by_key(|row| row.ix);
}

fn path_key(ix: u32) -> SectionKey {
    SectionKey::new(PATH, Some(ix))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/pages/path_rows/tests.rs"]
mod tests;

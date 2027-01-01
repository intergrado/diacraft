//! The formulas that name a row of a path by its number, rewritten to name the same row by the number it is written with.
//!
//! `Geometry1.X4` is the cell `X` of the row whose number is 4, on the sheet of the formula or on the one that a qualifier names: `Sheet.5!`, a shape's name,
//! `Pages[Plan]!Sheet.5!`. Which sheet that is, the evaluator says ([`Locator`]). Only the digits of the number are replaced. A number that no row has stays, and so does one after a call
//! (`LISTSHEETREF()!Geometry1.X4`), whose sheet is chosen when the formula runs, and one inside a text.

use std::ops::Range;
use std::sync::Arc;

use diacraft_calc::{Budget, EvalCtx, EvalOptions, Locator};
use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Owner, ShapeRef, SheetRef};
use diacraft_formula::{CellRef, Index, RefSpan, Segment, digits_value, parse, reference_spans};
use diacraft_sort::SharedSort as _;

use crate::pages::follow::{each_sheet, own_formulas};
use crate::pages::place::{Place, sheet_mut};

use super::PATH;
use super::looks::Looks;
use super::renumbered::Renumbered;

/// How many bytes of a formula one look goes over for the name of the section.
const BYTES_A_LOOK: usize = 16;

/// The cells of one sheet to write.
pub(super) struct Work {
    place: Place,
    cells: Vec<(CellAddr, Cell)>,
}

/// A row of a path as a reference names it.
struct Named {
    /// The number of the section.
    section: u32,
    row: u32,
    /// Where the digits of the row's number are in the formula.
    digits: Range<usize>,
}

/// The formulas of `doc` that name a row of `renumbered`, each as it is written. `None` when the looks end or the evaluator's budget does: then nobody knows all of them.
pub(super) fn followed(doc: &Document, renumbered: &Renumbered<'_>, looks: &Looks) -> Option<Vec<Work>> {
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    let mut locator = Locator::new(doc, &mut ctx);
    let mut found = Vec::new();
    each_sheet(doc, |place, sheet| {
        // A formula that says the section's name is read again to find what it names: one look for each byte.
        let asked = |source: &str| looks.take((source.len() / BYTES_A_LOOK).saturating_add(1)) && says_a_path(source) && looks.take(source.len());
        let formulas = own_formulas(sheet, asked);
        if formulas.is_empty() {
            return;
        }
        let place = place();
        let Some(at) = sheet_at(doc, &place) else { return };
        let mut cells = Vec::new();
        for (addr, cell, formula) in formulas {
            if let Some(text) = rewritten(&formula.source, &at, &mut locator, renumbered) {
                cells.push((addr, Cell { formula: FormulaSlot::Local(Arc::new(parse(&text))), ..cell.clone() }));
            }
        }
        if !cells.is_empty() {
            found.push(Work { place, cells });
        }
    });
    (looks.are_left() && !locator.exhausted()).then_some(found)
}

/// Puts the cells of `works` in the sheets of `doc`, a copy of the drawing they were found in.
pub(super) fn write(doc: &mut Document, works: Vec<Work>) {
    for Work { place, cells } in works {
        let Some(sheet) = sheet_mut(doc, &place) else { continue };
        for (addr, cell) in cells {
            // The cell is there, found at this address, so it is replaced in place and no limit is reached.
            let _ = sheet.set_cell(&addr, cell);
        }
    }
}

/// `source`, a formula on the sheet `at`, with each row of a path named by the number it is written with, and every other byte kept. `None` when nothing changes, and for a formula that does not read.
fn rewritten(source: &str, at: &SheetRef, locator: &mut Locator<'_, '_>, renumbered: &Renumbered<'_>) -> Option<String> {
    let mut edits: Vec<(Range<usize>, u32)> = Vec::new();
    for span in reference_spans(source).ok()? {
        let Some(Named { section, row, digits }) = row_named(source, &span) else { continue };
        let Some(SheetRef::Shape(shape)) = sheet_named(at, &span.reference, locator) else { continue };
        if let Some(new) = renumbered.after((shape, section), row).filter(|new| *new != row) {
            edits.push((digits, new));
        }
    }
    if edits.is_empty() {
        return None;
    }
    edits.shared_sort_by_key(|(digits, _)| digits.start);
    let mut out = String::with_capacity(source.len());
    // The text before `copied` is in `out`.
    let mut copied = 0_usize;
    for (digits, new) in edits {
        out.push_str(source.get(copied..digits.start)?);
        out.push_str(&new.to_string());
        copied = digits.end;
    }
    out.push_str(source.get(copied..)?);
    Some(out)
}

/// The sheet that the qualifiers of `reference` name in a formula on the sheet `at`. It is asked for a cell that any sheet can hold: the spelling of the path is not the question.
fn sheet_named(at: &SheetRef, reference: &CellRef, locator: &mut Locator<'_, '_>) -> Option<SheetRef> {
    if reference.qualifiers.is_empty() {
        return Some(at.clone());
    }
    let asked = CellRef { qualifiers: reference.qualifiers.clone(), path: vec![Segment::new("Width")] };
    locator.locate(at, &asked).map(|(sheet, _)| sheet)
}

/// The row of a path that a reference names by its number: `Geometry1.X4` or `Geometry1.X[4]`, the section's name in any case. `None` for a cell of the section itself (`Geometry1.NoFill`) and for a
/// cell of any other section.
fn row_named(source: &str, span: &RefSpan) -> Option<Named> {
    let ([section, cell], [_, place]) = (span.reference.path.as_slice(), span.segments.as_slice()) else { return None };
    let (word, number) = section.name.split_at_checked(PATH.len())?;
    if !word.eq_ignore_ascii_case(PATH) || section.index.is_some() {
        return None;
    }
    let section = digits_value(number.as_bytes())?.checked_sub(1)?;
    match &cell.index {
        Some(Index::Number(row)) => Some(Named { section, row: *row, digits: place.index.clone()? }),
        Some(Index::Name(_)) => None,
        None => {
            let name = source.get(place.name.clone())?;
            let bare = name.strip_suffix('\'').unwrap_or(name);
            let letters = bare.trim_end_matches(|c: char| c.is_ascii_digit());
            let start = place.name.start.checked_add(letters.len())?;
            Some(Named {
                section,
                row: digits_value(bare.get(letters.len()..)?.as_bytes())?,
                digits: start..place.name.start.checked_add(bare.len())?,
            })
        }
    }
}

/// Whether a text says the name of the section, in any case. Only such a formula need be read for what it names.
fn says_a_path(source: &str) -> bool {
    source.as_bytes().windows(PATH.len()).any(|word| word.eq_ignore_ascii_case(PATH.as_bytes()))
}

/// The sheet at `place`, as a reference is read on it.
fn sheet_at(doc: &Document, place: &Place) -> Option<SheetRef> {
    Some(match place {
        Place::Document => SheetRef::Document,
        Place::Style(at) => SheetRef::Style(doc.styles.get(*at)?.id),
        Place::Master(at) => SheetRef::Master(doc.masters.get(*at)?.id),
        Place::Page(at) => SheetRef::Page(doc.pages.get(*at)?.id),
        Place::MasterShape(at, path) => SheetRef::Shape(ShapeRef { owner: Owner::Master(doc.masters.get(*at)?.id), path: path.clone() }),
        Place::PageShape(at, path) => SheetRef::Shape(ShapeRef { owner: Owner::Page(doc.pages.get(*at)?.id), path: path.clone() }),
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/pages/path_rows/references/tests.rs"]
mod tests;

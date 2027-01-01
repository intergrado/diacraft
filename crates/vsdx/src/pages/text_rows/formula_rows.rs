//! The row of letters, paragraphs or tabs that a formula names by its number, as `Char.Size[2]` does.

use diacraft_doc::{Cell, Sheet, row_number_to_ix, section_spelling};
use diacraft_formula::{CellRef, Index, digits_value};

use super::{SECTIONS, is_past_the_first};

/// The cells of a sheet: its own, those of its sections and those of their rows.
pub(in crate::pages) fn cells_in(sheet: &Sheet) -> impl Iterator<Item = &Cell> {
    let of_sections = sheet.sections.iter().flat_map(|section| section.cells.values().chain(section.rows.iter().flat_map(|row| row.cells.values())));
    sheet.cells.values().chain(of_sections)
}

/// Whether a text says the name of one of [`SECTIONS`] as a reference spells it, in any case. Only such a formula need be read for what it names.
pub(in crate::pages) fn says_a_section(source: &str) -> bool {
    source.as_bytes().windows(4).any(|word| [b"char", b"para", b"tabs"].iter().any(|name| word.eq_ignore_ascii_case(*name)))
}

/// The place in [`SECTIONS`] of the section of which `reference` names a row past the first by its number: `Char.Size[2]`, or `Char.Size2`, is the row of `IX` 1. A reference to
/// a row of another shape counts for the shape that has the formula, and not for the other one.
pub(super) fn section_asked(reference: &CellRef) -> Option<usize> {
    let [section, cell] = reference.path.as_slice() else { return None };
    let number = match &cell.index {
        Some(Index::Number(number)) => *number,
        Some(Index::Name(_)) => return None,
        None => digits_value(cell.name.get(cell.name.trim_end_matches(|c: char| c.is_ascii_digit()).len()..)?.as_bytes())?,
    };
    if !is_past_the_first(row_number_to_ix(false, number)?) {
        return None;
    }
    let is_called = |name: &str| section.name.eq_ignore_ascii_case(name);
    SECTIONS.iter().position(|name| is_called(name) || section_spelling(name).is_some_and(is_called))
}

//! The cells of a whole row of letters or paragraphs, the way a VSDX file holds each row past the first (`docs/commands/file.md`).
//!
//! The program that opens such a file takes a cell that a row of `IX` 1 or more lacks from nowhere, and draws the letters of the row on top of one another. So a writer states each of the 17 cells of
//! `Character` and of the 13 of `Paragraph` there. [`row_cells`] has the 12 of each section that the renderer assumes a value for; the others are here: no transparency, no gap after a bullet, no face
//! for Asian and complex scripts, and the face and the language that words with none of their own have in the file ([`Unsaid`]).

use std::collections::BTreeMap;

use crate::parts::document::Document;
use crate::sheet::cell::Cell;
use crate::sheet::name::CellName;
use crate::sheet::root_face::{self, DEFAULT_FACE};
use crate::sheet::root_text::row_cells;
use crate::sheet::value::Value;

const CHARACTER: &str = "Character";
const FONT: &str = "Font";
const LANGUAGE: &str = "LangID";
/// The value of a face cell that names no face.
const NO_FACE: &str = "0";

/// The cells of a whole row that [`row_cells`] does not have, but for the face and the language: the section, the name and what a cell that is not there reads as.
const BESIDE: [(&str, &str, &str); 4] = [
    (CHARACTER, "AsianFont", NO_FACE),
    (CHARACTER, "ComplexScriptFont", NO_FACE),
    (CHARACTER, "ColorTrans", "0"),
    ("Paragraph", "TextPosAfterBullet", "0"),
];

/// What the words of a drawing have where no cell of it gives them a face or a language.
#[derive(Clone, Copy, Debug)]
pub struct Unsaid<'a> {
    /// The face: the one that the first row of the text has from the root style of the file, or `0`.
    pub face: &'a str,
    pub language: &'a str,
}

impl<'a> Unsaid<'a> {
    /// What it is in a VSDX file written from the model of `doc`, for words in `language`: a writer states the default face on the root of some ([`root_face::ours`]).
    pub fn of(doc: &Document, language: &'a str) -> Unsaid<'a> {
        Unsaid::under_a_root(root_face::ours(doc), language)
    }

    /// What it is in a file whose root style says the default face, or says no face. **A row says what the root does**: one that named the default face under a root that names none would set its words in
    /// another face than the first row of the text has there.
    pub fn under_a_root(says_the_default_face: bool, language: &'a str) -> Unsaid<'a> {
        Unsaid { face: if says_the_default_face { DEFAULT_FACE } else { NO_FACE }, language }
    }

    /// Whether `cell`, the cell `name` of a row, stands for the face that is unsaid and does not name it.
    fn has_to_name_the_face(&self, name: &str, cell: &Cell) -> bool {
        self.face != NO_FACE && names_no_face(name, cell)
    }
}

/// The cells of a whole row of `section`, each with what it reads as where nothing gives it. None for a section that is neither `Character` nor `Paragraph`.
pub fn whole_row_cells<'a>(section: &'a str, unsaid: &Unsaid<'a>) -> impl Iterator<Item = (&'static str, &'a str)> + 'a {
    let assumed = row_cells(section).map(|cell| (cell.name, cell.value));
    let beside = BESIDE.iter().filter(move |(of, _, _)| *of == section).map(|(_, name, value)| (*name, *value));
    let of_letters = [(FONT, unsaid.face), (LANGUAGE, unsaid.language)];
    assumed.chain(beside).chain(of_letters.into_iter().filter(move |_| section == CHARACTER))
}

/// Whether the cell is a face that names none: `0` or nothing, which reads as the default face.
pub fn names_no_face(name: &str, cell: &Cell) -> bool {
    name == FONT && cell.formula.text().is_none() && cell.value.as_ref().is_none_or(|value| matches!(value.text(), "" | "0"))
}

/// Whether `cells` are a whole row of `section`: each cell of it is there, and its face is named where the root's is. True for a section whose rows need not be whole.
pub fn is_whole_row(section: &str, unsaid: &Unsaid<'_>, cells: &BTreeMap<CellName, Cell>) -> bool {
    whole_row_cells(section, unsaid).all(|(name, _)| cells.get(name).is_some_and(|cell| !unsaid.has_to_name_the_face(name, cell)))
}

/// Makes `cells` a whole row of `section`: **each cell it lacks** is given what it reads as where nothing gives it. A cell that is there is never changed, but for a face that names none where the
/// root names one. → how many were given.
pub fn make_whole_row(section: &str, unsaid: &Unsaid<'_>, cells: &mut BTreeMap<CellName, Cell>) -> usize {
    let mut given = 0usize;
    for (name, value) in whole_row_cells(section, unsaid) {
        if cells.get(name).is_none_or(|cell| unsaid.has_to_name_the_face(name, cell)) {
            cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
            given = given.saturating_add(1);
        }
    }
    given
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/sheet/whole_row/tests.rs"]
mod tests;

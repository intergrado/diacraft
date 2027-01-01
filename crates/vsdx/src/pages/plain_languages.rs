//! The language cells a VSDX file is written with.
//!
//! **A language is held as a plain tag**: `<Cell N="LangID" V="fr-FR"/>`, with no `F` and no `U`, in every cell the sample files hold (75,418 `Character`
//! cells, and every `Shape Data` one that holds a value; none holds a number). A cell that holds a **string formula** (`F="&quot;fr-FR&quot;"` with
//! `U="STR"`, which is what typing `"fr-FR"` in the formula bar makes) gives a text where the cell is a language: the program that opens the file reads that
//! as an error and falls back to a language of its own, so the language is lost (it read `#VALUE!` and 8192 for `Char.LangID="en-US"`). Every writer
//! therefore gives such a cell the form the files hold, the tag the formula says, with no formula and no unit ([`plain_languages`]). The drawing the caller
//! keeps is not changed (as `names.rs` and `write/from_model/root.rs` leave it): the file holds the tag.

use std::sync::Arc;

use diacraft_doc::alt_text::STRING_UNIT;
use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Lookup, SectionKey, Sheet, Value};
use diacraft_formula::Expr;

use crate::pages::written_cells::rewritten;

/// The cells directly under a sheet that hold a language.
const DIRECT: [&str; 2] = ["LangID", "DocLangID"];

/// The sections whose rows hold a language in a cell called `LangID`.
const SECTIONS: [&str; 2] = ["Character", "Property"];

/// The cell as the files hold a language: the tag its string formula says, with no formula and no unit. `None` when it is held so already, or when its formula is something else than a
/// string (the person's own).
fn plain_form(cell: &Cell) -> Option<Cell> {
    let says_a_string = cell.unit.as_deref().is_some_and(|unit| unit.trim().eq_ignore_ascii_case(STRING_UNIT));
    let literal = match &cell.formula {
        FormulaSlot::Local(formula) => match &formula.ast {
            Ok(Expr::Str(text)) => Some(Arc::clone(text)),
            // A formula that is no string, or does not parse, is kept whatever unit it has.
            _ => return None,
        },
        _ => None,
    };
    if literal.is_none() && !says_a_string {
        return None;
    }
    let mut plain = cell.clone();
    if let Some(text) = literal {
        plain.formula = FormulaSlot::Absent;
        plain.value = Some(Value::from_text(&text));
        plain.error = None;
    }
    if says_a_string {
        plain.unit = None;
    }
    Some(plain)
}

/// The language cells of `sheet` that are to be written, with their addresses, **leaving out a cell that `held` (the baseline's sheet of the same item) holds as it is**.
fn plain_sheet(sheet: &Sheet, held: Option<&Sheet>) -> Vec<(CellAddr, Cell)> {
    crate::work::language_sheet();
    let mut out: Vec<(CellAddr, Cell)> = Vec::new();
    let mut take = |addr: CellAddr, cell: &Cell, next: Cell| {
        let as_filed = held.is_some_and(|file| matches!(file.lookup(&addr), Lookup::Found(filed) if filed == cell));
        if !as_filed {
            crate::work::language_cell();
            out.push((addr, next));
        }
    };
    for name in DIRECT {
        if let Some(cell) = sheet.cell(name)
            && let Some(next) = plain_form(cell)
        {
            take(CellAddr::direct(name), cell, next);
        }
    }
    for section in sheet.sections.iter().filter(|section| !section.del && SECTIONS.contains(&section.name.as_str())) {
        // A hostile sheet may hold two sections of one key, and two rows of one: an address names the first of each, so a cell of the second is no cell this can write (it is left as it is).
        if !sheet.section(&SectionKey::new(section.name.as_str(), section.ix)).is_some_and(|first| Arc::ptr_eq(first, section)) {
            continue;
        }
        for row in section.rows.iter().filter(|row| !row.del) {
            let Some(cell) = row.cells.get("LangID") else { continue };
            let Some(next) = plain_form(cell) else { continue };
            let Some(key) = row.key(section.name.as_str()) else { continue };
            if !section.row(&key).is_some_and(|first| Arc::ptr_eq(first, row)) {
                continue;
            }
            take(CellAddr::in_row(section.name.as_str(), section.ix, key, "LangID"), cell, next);
        }
    }
    out
}

/// The drawing `doc` with every language cell written as the files hold one, the tag alone, or `None` when every one is held so already or is the person's own formula (the common
/// case, which copies nothing).
///
/// * **The cells.** The cells `LangID` and `DocLangID` directly under a sheet (a shape's, a master's, a style's, a page's and the document's) and the `LangID` of the rows of a `Character` and a
///   `Property` section. An `Annotation` row's `LangID` is a number of the legacy files and is left as it is.
/// * **What is rewritten.** A cell whose formula is a string of its own (`"fr-FR"`, parsed as a string and nothing more) is the tag alone. A unit `STR` on a language cell is taken off whatever
///   formula it has, except where the formula is something else: **a formula that is no string** (it reads another cell, it calls a function) is the person's and is written as it is, with its unit.
/// * **A cell the file holds is not rewritten.** A save into a file leaves a cell that the file holds in this very form as it is, so a save with no edit writes what it read, and an edit of another
///   cell does not touch it, nor does an edit that moves the page or the shape in its list. A cell the edit wrote, or one the file does not hold there, is written as the tag alone, and the patch takes the formula and the unit that the file's cell had out of
///   the file.
/// * **A number is a tag's twin and is kept.** A cell that holds `1036` is no string formula: it is read as the language `fr-FR` (`diacraft_doc::lang`) and written back as the file had it.
///
/// The three writers ask for the drawing they write (`write::write_new`, whose drawing the model writer is handed, and a save into a file in `write::run`), and so does the engine before it
/// writes a drawing from the model, so that the check after the save compares the file with the drawing it was written from. The walk and its cost are [`rewritten`]'s.
///
/// `baseline` is the drawing a file was read as, for a save into that file: a cell of `doc` that the baseline holds as it is stands as it is, whatever its form. With `None` (a drawing never saved,
/// a model written from the model alone) every cell is looked at.
pub fn plain_languages(doc: &Document, baseline: Option<&Document>) -> Option<Document> {
    rewritten(doc, baseline, &plain_sheet)
}

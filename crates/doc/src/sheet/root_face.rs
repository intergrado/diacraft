//! The face and language cells a file written from the model holds on its root style, `No Style` (of `docs/commands/file.md`).
//!
//! **Why a file says them.** The reference application draws words whose root style names no face in a serif face of the machine's own. It draws them in the root's face when the root names all four text
//! cells, `Font`, `AsianFont`, `ComplexScriptFont` and `LangID`; one or two of them change nothing.
//!
//! **They are the file's and not the drawing's**, as the wider blocks of labels are. A `Font` naming the default face reads here as a face that a machine without Calibri lacks and as a name in the Font
//! box, and a `LangID` in a drawing that states no language takes the place of the person's language for spelling. So a writer puts the cells in ([`stated`]) and a reader of a file that DiaCraft wrote
//! takes them out again ([`taken_out`]).
//!
//! **Which drawings they are for** ([`ours`]). A drawing that came from no VSDX package, and one that reads back from a file that a writer of DiaCraft's stated them in: its package names DiaCraft and
//! its font table lists [`DEFAULT_FACE`] by name alone, the row that writer adds. A file of another program keeps its cells and is given none, also after DiaCraft has written it: its table tells more of
//! a face than the name.

use std::sync::Arc;

use crate::lang::stated_language;
use crate::parts::document::Document;
use crate::parts::part::Style;
use crate::sheet::cell::Cell;
use crate::sheet::name::CellName;
use crate::sheet::order::CellPlace;
use crate::sheet::root_text::came_from_a_vsdx_package;
use crate::sheet::value::Value;
use crate::sheet::{CellAddr, Lookup, Row, RowKey, SectionKey, Sheet};

/// The face a root style names: the default face of DiaCraft.
pub const DEFAULT_FACE: &str = "Calibri";
/// The value of a face cell that names no face.
const NO_FACE: &str = "0";
const CHARACTER: &str = "Character";
const FONT: &str = "Font";
const ASIAN_FONT: &str = "AsianFont";
const COMPLEX_FONT: &str = "ComplexScriptFont";
const LANG_ID: &str = "LangID";

/// The cell `name` of row 0 of the `Character` section.
fn address(name: &str) -> CellAddr {
    CellAddr::in_row(CHARACTER, None, RowKey::Ix(0), name)
}

/// Row 0 of the `Character` section of `sheet`, when it holds one.
fn face_row(sheet: &Sheet) -> Option<&Row> {
    sheet.section(&SectionKey::new(CHARACTER, None))?.row(&RowKey::Ix(0)).map(|row| &**row)
}

/// The text the cell `name` of `sheet` holds, `None` for none.
fn held<'a>(sheet: &'a Sheet, name: &str) -> Option<&'a str> {
    match sheet.lookup(&address(name)) {
        Lookup::Found(cell) => cell.value.as_ref().map(Value::text),
        _ => None,
    }
}

/// Whether a writer has `name` to state in `sheet`: it holds no such cell, or one with no formula whose value names nothing. **A cell of a deleted row or section is the file's word that there is
/// none**, and stays.
fn lacks(sheet: &Sheet, name: &str, names_nothing: &[&str]) -> bool {
    match sheet.lookup(&address(name)) {
        Lookup::Missing => true,
        Lookup::Found(cell) => cell.formula.text().is_none() && cell.value.as_ref().is_none_or(|value| names_nothing.contains(&value.text())),
        Lookup::Deleted => false,
    }
}

/// Whether the cells of `row` were read in the order a row DiaCraft made is written in: the row of a file DiaCraft wrote, read back. Its order is then no file's own, and a cell a writer adds takes
/// its place in it and not its end, so that the row is written as it was.
fn read_as_new(row: &Row) -> bool {
    let Some(read) = row.cells.read_order() else { return false };
    let as_new: Vec<CellName> = row.cells.names_as_new(CellPlace::Row(CHARACTER));
    read.iter().filter(|name| row.cells.contains_key(name.as_str())).eq(as_new.iter())
}

/// `style` with the cells of the four that it lacks added: `Font` is [`DEFAULT_FACE`] where the root names none, `AsianFont` and `ComplexScriptFont` 0, `LangID` `language`. `None` when it lacks none.
#[must_use]
pub fn stated(style: &Style, language: &str) -> Option<Style> {
    let wanted: [(&str, &str, &[&str]); 4] =
        [(FONT, DEFAULT_FACE, &["", NO_FACE]), (ASIAN_FONT, NO_FACE, &[""]), (COMPLEX_FONT, NO_FACE, &[""]), (LANG_ID, language, &[""])];
    let as_new = face_row(&style.sheet).is_some_and(read_as_new);
    let mut sheet = Sheet::clone(&style.sheet);
    let mut added = 0usize;
    for (name, value, names_nothing) in wanted {
        // A refusal is a limit of the sheet: the cell is then left as it was.
        if lacks(&sheet, name, names_nothing) && sheet.set_cell(&address(name), Cell::constant(Value::from_text(value))).is_ok() {
            added += 1;
        }
    }
    if added == 0 {
        return None;
    }
    if as_new && let Ok(row) = sheet.row_mut(&SectionKey::new(CHARACTER, None), &RowKey::Ix(0)) {
        row.cells.set_read_order(None);
    }
    Some(Style { sheet: Arc::new(sheet), ..style.clone() })
}

/// Whether the font table of `doc` lists [`DEFAULT_FACE`] by name alone: the row a writer of DiaCraft's adds for the face it names.
fn lists_the_face_by_name(doc: &Document) -> bool {
    doc.fonts.iter().any(|face| &*face.name_u == DEFAULT_FACE && face.raw.is_empty())
}

/// Whether the face and language cells of the root style are DiaCraft's to state when `doc` is written from the model: it came from no VSDX package, or its package names DiaCraft and its font table
/// lists [`DEFAULT_FACE`] by name alone.
#[must_use]
pub fn ours(doc: &Document) -> bool {
    !came_from_a_vsdx_package(doc) || (doc.vsdx.as_deref().is_some_and(|package| package.names_diacraft()) && lists_the_face_by_name(doc))
}

/// Takes out of the root style of `doc`, a drawing just read from a VSDX file, what a writer of DiaCraft's stated there: the three face cells as [`stated`] writes them, and the `LangID` of a
/// drawing that states no language. `names_diacraft` says whether the package names DiaCraft as its application.
pub fn taken_out(doc: &mut Document, names_diacraft: bool) {
    let Some(at) = doc.styles.iter().position(|style| style.id == 0) else { return };
    let Some(style) = doc.styles.get(at) else { return };
    if !(names_diacraft && held(&style.sheet, FONT) == Some(DEFAULT_FACE) && lists_the_face_by_name(doc)) {
        return;
    }
    let mut sheet = Sheet::clone(&style.sheet);
    for (name, ours) in [(FONT, DEFAULT_FACE), (ASIAN_FONT, NO_FACE), (COMPLEX_FONT, NO_FACE)] {
        if held(&sheet, name) == Some(ours) {
            sheet.remove_cell(&address(name));
        }
    }
    if stated_language(doc).is_none() {
        sheet.remove_cell(&address(LANG_ID));
    }
    let changed = Style { sheet: Arc::new(sheet), ..Style::clone(style) };
    // `at` is a place the list holds, so `set` cannot refuse it.
    let _ = doc.styles.set(at, Arc::new(changed));
}

/// Whether the root of `doc` names a face of its own, or says that there is none: a save into a file writes that over the default face a writer named there.
#[must_use]
pub fn names_another_face(doc: &Document) -> bool {
    let Some(root) = doc.style(0) else { return false };
    match root.sheet.lookup(&address(FONT)) {
        Lookup::Missing => false,
        Lookup::Found(cell) => cell.value.as_ref().is_some_and(|value| !["", NO_FACE, DEFAULT_FACE].contains(&value.text())),
        Lookup::Deleted => true,
    }
}

/// Puts each cell a writer states on the root as `drawing`, the drawing saved, holds it, in `read_back`, what a save into a file reads as: the baseline of the next save, which would take out of the
/// file a cell it held and the drawing did not. [`taken_out`] knows the cells by the row of the default face, which is no such mark where the drawing's own row of that face tells more of it, and
/// leaves the `LangID` of a drawing that states a language.
pub fn as_the_drawing_holds(read_back: &mut Document, drawing: &Document) {
    let Some(at) = read_back.styles.iter().position(|style| style.id == 0) else { return };
    let (Some(style), Some(given)) = (read_back.styles.get(at), drawing.style(0)) else { return };
    let mut sheet = Sheet::clone(&style.sheet);
    for name in [FONT, ASIAN_FONT, COMPLEX_FONT, LANG_ID] {
        let names_nothing: &[&str] = if name == FONT { &["", NO_FACE] } else { &[""] };
        if !lacks(&given.sheet, name, names_nothing) || held(&sheet, name).is_some_and(|value| !states(name, value)) {
            continue;
        }
        match given.sheet.lookup(&address(name)) {
            // A refusal is a limit of the sheet: the cell is then left as it was read.
            Lookup::Found(cell) if sheet.set_cell(&address(name), cell.clone()).is_ok() => {}
            Lookup::Found(_) | Lookup::Deleted => {}
            Lookup::Missing => {
                sheet.remove_cell(&address(name));
            }
        }
    }
    if sheet == *style.sheet {
        return;
    }
    let changed = Style { sheet: Arc::new(sheet), ..Style::clone(style) };
    // `at` is a place the list holds, so `set` cannot refuse it.
    let _ = read_back.styles.set(at, Arc::new(changed));
}

/// Whether the cell `name` of the root's row 0 that holds `value` is one a writer states on a root that lacks it: a file may hold it where the drawing does not.
#[must_use]
pub fn states(name: &str, value: &str) -> bool {
    match name {
        FONT => value == DEFAULT_FACE,
        ASIAN_FONT | COMPLEX_FONT => value == NO_FACE,
        LANG_ID => !value.is_empty(),
        _ => false,
    }
}

/// Whether a file that reads without the cell `name` of the root's row 0, or with another value, keeps what the drawing `doc` had there: a face that is the default one or none, which a writer
/// states and a reader takes out, or the language of a drawing that states none.
#[must_use]
pub fn reads_alike(doc: &Document, name: &str, before: &str, after: Option<&str>) -> bool {
    let no_face = |value: &str| value.is_empty() || value == NO_FACE || value == DEFAULT_FACE;
    match name {
        FONT | ASIAN_FONT | COMPLEX_FONT => no_face(before) && after.is_none_or(no_face),
        LANG_ID => after.is_none() && stated_language(doc).is_none(),
        _ => false,
    }
}

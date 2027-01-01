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

use std::convert::Infallible;
use std::sync::Arc;

use crate::held::restamp::{GivenRow, restamp};
use crate::lang::stated_language;
use crate::parts::document::{Document, FaceName};
use crate::parts::part::Style;
use crate::parts::shape::Shape;
use crate::sheet::cell::Cell;
use crate::sheet::name::CellName;
use crate::sheet::order::CellPlace;
use crate::sheet::resolve::{Resolved, Resolver};
use crate::sheet::root_text::came_from_a_vsdx_package;
use crate::sheet::sheet_ref::{Owner, ShapeRef, SheetRef};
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

/// The row of the font table of `doc` that lists [`DEFAULT_FACE`] by name alone: the one a writer of DiaCraft's adds for the face it names.
fn row_by_name(doc: &Document) -> Option<&FaceName> {
    doc.fonts.iter().find(|face| &*face.name_u == DEFAULT_FACE && face.raw.is_empty())
}

/// Whether the font table of `doc` has such a row ([`row_by_name`]).
fn lists_the_face_by_name(doc: &Document) -> bool {
    row_by_name(doc).is_some()
}

/// Whether the face and language cells of the root style are DiaCraft's to state when `doc` is written from the model: it came from no VSDX package, or its package names DiaCraft and its font table
/// lists [`DEFAULT_FACE`] by name alone.
#[must_use]
pub fn ours(doc: &Document) -> bool {
    !came_from_a_vsdx_package(doc) || mark(doc).is_some()
}

/// The row of the font table by which the cells of the root of `doc`, a drawing with a package that names DiaCraft, are known to be DiaCraft's to state ([`ours`]). **A file of another kind has to hold it**: no words
/// need name the face, and without the row the next VSDX file has a root that names none.
#[must_use]
pub fn mark(doc: &Document) -> Option<&FaceName> {
    doc.vsdx.as_deref().filter(|package| package.names_diacraft()).and_then(|_| row_by_name(doc))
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

/// Takes the default face out of the texts of `doc`, a drawing just opened from a VSDX file of which [`taken_out`] took it from the root: out of each row of letters past the first that names it, where the first row of
/// the text names no face. **A writer states the face of the root in every such row** ([`crate::whole_row`]), so that the row says no more than the first does, and the drawing was made without it: held as a
/// choice, it would give a part of one text a font of its own in a file of another format. `names_diacraft` says whether the package names DiaCraft as its application. A row that names another face keeps it, and so does each row of a text whose first row names a face, or that would show
/// the face of a row of its master without the cell. A person's own choice of the default face for a part of such a text cannot be told from the writer's word, and goes with it; the text shows the same.
pub fn taken_out_of_the_rows(doc: &mut Document, names_diacraft: bool) {
    if !names_diacraft
        || !lists_the_face_by_name(doc)
        || doc.style(0).is_none_or(|root| held(&root.sheet, FONT).is_some_and(|face| !names_nothing(face)))
    {
        return;
    }
    let mut found: Vec<(ShapeRef, Vec<u32>)> = Vec::new();
    {
        let resolver = Resolver::new(doc);
        let pages = doc.pages.iter().map(|page| (Owner::Page(page.id), &page.shapes));
        let masters = doc.masters.iter().map(|master| (Owner::Master(master.id), &master.shapes));
        // (Most lists have no such row, and are looked through once.)
        let lists = pages.chain(masters).filter(|(_, shapes)| shapes.walk().any(|(shape, _)| rows_of_the_default_face(shape).next().is_some()));
        let mut left: Vec<(ShapeRef, &Shape)> = Vec::new();
        for (owner, shapes) in lists {
            left.extend((0u32..).zip(shapes.iter()).map(|(at, shape)| (ShapeRef::top(owner, at), &**shape)));
            while let Some((at, shape)) = left.pop() {
                left.extend((0u32..).zip(shape.children.iter()).map(|(member, shape)| (at.child(member), &**shape)));
                let rows = rows_of_the_writers(&resolver, &SheetRef::Shape(at.clone()), shape);
                found.extend((!rows.is_empty()).then_some((at, rows)));
            }
        }
    }
    for (at, rows) in found {
        if let Some(shape) = doc.shape_to_change(&at) {
            take_the_face_out(shape, &rows);
        }
    }
}

/// Takes the face out of the rows of letters `rows` of `shape`. **What an `.odg` stated of the styles of its text rides in a VSDX file and is told by the rows**, so it is stamped by the rows as they are then, as a writer stamped it
/// by the rows that it made whole ([`restamp`]).
fn take_the_face_out(shape: &mut Shape, rows: &[u32]) {
    let of = |shape: &Shape, section: &str| -> Vec<Arc<Row>> {
        shape.sheet.section(&SectionKey::new(section, None)).map_or_else(Vec::new, |section| section.rows.iter().cloned().collect())
    };
    let letters = of(shape, CHARACTER);
    let read =
        letters.iter().map(|row| (false, Arc::clone(row))).chain(of(shape, "Paragraph").into_iter().map(|row| (true, row))).collect::<Vec<_>>();
    let mut sheet = shape.counted_sheet();
    for ix in rows {
        sheet.remove_cell(&CellAddr::in_row(CHARACTER, None, RowKey::Ix(*ix), FONT));
    }
    // (The rows are as many as they were, each in its place.)
    let changed = letters.iter().zip(of(shape, CHARACTER)).filter(|(was, now)| was.cells != now.cells);
    let changed: Vec<GivenRow> = changed.map(|(was, now)| GivenRow::whole(false, was, Row::clone(&now))).collect();
    if let Some(text) = &mut shape.text {
        let Ok(()) = restamp::<Infallible>(text, &changed, &read, &mut |_| Ok(()));
    }
}

/// Whether `face`, the value of a face cell, names none.
fn names_nothing(face: &str) -> bool {
    face.is_empty() || face == NO_FACE
}

/// The numbers of the rows of letters past the first of `shape` that name the default face by a plain value.
fn rows_of_the_default_face(shape: &Shape) -> impl Iterator<Item = u32> + '_ {
    let rows = shape.sheet.section(&SectionKey::new(CHARACTER, None)).into_iter().flat_map(|section| section.rows.iter());
    let named = rows.filter(|row| {
        let cell = row.cells.get(FONT).filter(|cell| !row.del && cell.formula.text().is_none());
        cell.and_then(|cell| cell.value.as_ref()).is_some_and(|value| value.text() == DEFAULT_FACE)
    });
    named.filter_map(|row| row.ix.filter(|ix| *ix > 0))
}

/// Those of them that [`taken_out_of_the_rows`] takes the face from.
fn rows_of_the_writers(resolver: &Resolver<'_>, sheet: &SheetRef, shape: &Shape) -> Vec<u32> {
    let mut rows = rows_of_the_default_face(shape).peekable();
    let face = |ix: u32| CellAddr::in_row(CHARACTER, None, RowKey::Ix(ix), FONT);
    let is_silent = |found: Option<Resolved<'_>>, silent: fn(&str) -> bool| {
        found.and_then(|found| found.value.cell?.value.as_ref()).is_none_or(|value| silent(value.text()))
    };
    if rows.peek().is_none() || !is_silent(resolver.resolve(sheet, &face(0)), names_nothing) {
        return Vec::new();
    }
    // (What stands under the row, where it is a shape of a master.)
    rows.filter(|ix| is_silent(resolver.resolve_inherited(sheet, &face(*ix)), |under| names_nothing(under) || under == DEFAULT_FACE)).collect()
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

//! Whether a page grows by itself, and the sheet that it grows by on a page from a `.drawio` file: the page format of that file.
//! The page's row `User.drawio_paper` holds the format in px. A format that is no paper has no `PaperKind` to name it: the page says
//! `DrawingResizeType` 2, so that another program keeps it, and the row [`AUTO_ROW`] says that it grows here.

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, RowKey, SectionKey, SheetRef, Source};
use diacraft_mxfile::{PRINT_PAPER_ROW, PrintScale};

use crate::draw::Problem;
use crate::draw::page_fit::{make_whole, whole_sheets};
use crate::draw::page_setup::{Geometry, apply_resize_type, number_if_set};
use crate::draw::paper::Orientation;
use crate::draw::read::Reader;
use crate::drawiofile::printer_paper::printer_paper;

/// The `User` row of a page's sheet that says a page of a format that is no paper has Auto Size on, with the value 1.
pub(crate) static AUTO_ROW: &str = "drawio_auto_size";

/// Whether a page grows by itself: 1 says so, 0 defers to `DrawingSizeType` 0, and **a page that says nothing has it on**. Any other number says no, but for the 2 of a page that
/// [`AUTO_ROW`] keeps on while it is a count of whole sheets of its file's format.
pub(crate) fn auto_size_on(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    match said_resize_type(reader, sheet) {
        None => true,
        Some(v) if near(v, 1.0) => true,
        Some(v) if near(v, 0.0) => number_if_set(reader, sheet, "DrawingSizeType").is_none_or(|t| near(t, 0.0)),
        Some(v) => near(v, 2.0) && kept_by_row(reader, sheet),
    }
}

/// Turns Auto Size on or off for the page: `DrawingResizeType` 1 or 2, or the row of a page of its file's format. A page that is in the state asked for already is left alone, whatever
/// cells say so. → whether the document changed.
pub(crate) fn set_auto_size(doc: &mut Document, page: u32, on: bool) -> Result<bool, Problem> {
    if doc.page(page).is_none() {
        return Err(Problem::bad(format!("there is no page {page}")));
    }
    if by_row(&Reader::new(doc), page) {
        return Ok(set_row(doc, page, on));
    }
    // A page of a file's format that was given a paper since has the row still, and the 2 that goes with it: turned off, it has neither to say that it is on.
    let is_dropped = !on && drop_row(doc, page);
    if auto_size_on(&Reader::new(doc), &SheetRef::Page(page)) == on {
        return Ok(is_dropped);
    }
    Ok(apply_resize_type(doc, page, on)? || is_dropped)
}

/// The sheet of Auto Size of page `page`, in paper inches, when that is the format of its file: the page has no `PaperKind`, or the one that the format is. Turned when `PrintPageOrientation`
/// says the other way; a value of 0 holds it the way the page is.
pub(in crate::draw) fn format_sheet(reader: &Reader<'_>, page: u32, g: &Geometry) -> Option<(f64, f64)> {
    let (width, height) = file_format(reader, page)?;
    if g.paper.kind.is_some() && g.paper.kind != printer_paper(width, height).0 {
        return None;
    }
    let (width, height) = (width * 0.01, height * 0.01);
    let said = g.paper.orientation_set || reader.is_set(&SheetRef::Page(page), &CellAddr::direct("PrintPageOrientation"));
    let way = if said { g.paper.orientation } else { Orientation::of(width, height) };
    Some(if Orientation::of(width, height) == way { (width, height) } else { (height, width) })
}

/// Takes the row that keeps Auto Size on away from the page, if it has it. → whether the document changed.
pub(in crate::draw) fn drop_row(doc: &mut Document, page: u32) -> bool {
    let key = SectionKey::new("User", None);
    let place = doc
        .page(page)
        .and_then(|p| p.sheet.section(&key))
        .and_then(|section| section.rows.iter().position(|row| row.name.as_deref() == Some(AUTO_ROW)));
    let Some(place) = place else { return false };
    let Some(mut sheet) = doc.counted_mut(&SheetRef::Page(page)) else { return false };
    sheet.section_mut(&key).map(|section| section.remove_rows(&[place])).is_ok()
}

/// Puts the row that keeps Auto Size on onto the page's sheet. → whether the document changed.
pub(crate) fn put_row(doc: &mut Document, page: u32) -> bool {
    let addr = CellAddr::in_row("User", None, RowKey::name(AUTO_ROW), "Value");
    doc.counted_mut(&SheetRef::Page(page)).is_some_and(|mut sheet| sheet.set_cell(&addr, Cell::text_constant("1")).is_ok())
}

/// The page format of the file in px, when the page holds it.
fn file_format(reader: &Reader<'_>, page: u32) -> Option<(f64, f64)> {
    PrintScale::from_rows("1", &row_text(reader, &SheetRef::Page(page), PRINT_PAPER_ROW)?).map(|held| held.paper)
}

/// Whether Auto Size of the page is kept by the row and not by the cell: a page of a file's format that no paper is, which says 2.
fn by_row(reader: &Reader<'_>, page: u32) -> bool {
    let sheet = SheetRef::Page(page);
    said_resize_type(reader, &sheet).is_some_and(|v| near(v, 2.0))
        && number_if_set(reader, &sheet, "PaperKind").is_none()
        && file_format(reader, page).is_some()
}

/// Writes or takes away the row. Turned on, a page that is no count of whole sheets is made one first, as the first edit would: the row counts on such a page only.
fn set_row(doc: &mut Document, page: u32, on: bool) -> bool {
    if !on {
        return drop_row(doc, page);
    }
    if auto_size_on(&Reader::new(doc), &SheetRef::Page(page)) {
        return false;
    }
    let grown = make_whole(doc, page);
    put_row(doc, page) || grown
}

/// Whether the row keeps Auto Size on for this page: it is there, and the page is a count of whole sheets (a size that was set stays).
fn kept_by_row(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    let SheetRef::Page(page) = sheet else { return false };
    row_text(reader, sheet, AUTO_ROW).is_some_and(|text| text == "1") && whole_sheets(reader.doc(), *page)
}

/// The text of the `User` row `name` of the sheet, if it holds one.
fn row_text(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    let addr = CellAddr::in_row("User", None, RowKey::name(name), "Value");
    let found = reader.resolver().resolve(sheet, &addr)?;
    reader.worked().text_of(sheet, &addr, &found).filter(|text| !text.is_empty())
}

/// The `DrawingResizeType` that the page, or a style on its way, holds as a value: a root's `No Formula` 0 is none.
fn said_resize_type(reader: &Reader<'_>, sheet: &SheetRef) -> Option<f64> {
    let value = reader.resolver().resolve(sheet, &CellAddr::direct("DrawingResizeType"))?.value;
    let of_root = matches!(value.source, Source::Style { id: 0, .. });
    let unsaid = of_root && value.cell.is_some_and(|cell| cell.formula == FormulaSlot::NoFormula);
    if unsaid { None } else { number_if_set(reader, sheet, "DrawingResizeType") }
}

/// Whether the number `v` of a cell that holds a code says `n`.
fn near(v: f64, n: f64) -> bool {
    (v - n).abs() < 0.5
}

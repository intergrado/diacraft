//! A report written as a PDF file: the layout's sheets as pages, with bookmarks, links, a tag tree and the report's title.
//!
//! The way of it is that of a print (`export_sheets`): the writer runs under `craft-pdf`'s guard, the renderer's print colour is put back, the drawing is counted while it is written,
//! and every end is in words. A file with a sheet missing is never given. The same report gives the same bytes: the file holds no date.

use craft_pdf::write::{self as pdf_write, Metadata, Writer, backend as krilla};
use diacraft_doc::Document;
use diacraft_fonts::FontDb;
use diacraft_render::export::ExportError;
use diacraft_render::print::{PrintColor, Sheet as Drawing};
use diacraft_render::{Renderer, Skipped};
use diacraft_report::html::lang_attr;
use diacraft_report::{Block, Report};
use web_time::Instant;

use super::bookmarks::bookmarks;
use super::lay::{Plan, plan, sheets};
use super::paint::Painter;
use super::prose_error::ProseError;
use super::prose_options::ProseOptions;
use super::shape_links::ShapeLinks;
use crate::Failure;
use crate::print::{MAX_PRINT_BYTES, MAX_PRINT_TIME, size_in_words};

/// What the pictures of a report are drawn from.
pub struct Pictures<'a> {
    pub renderer: &'a mut Renderer,
    pub doc: &'a Document,
    /// The part of a page that each slot of the report shows: slot `n` is `sheets[n]`.
    pub sheets: &'a [Drawing],
    /// Whether the pictures are in colour or in greys.
    pub color: PrintColor,
    /// Where a click on the shapes of the pictures goes: the table the web page's pictures get too.
    pub links: &'a ShapeLinks,
}

/// What [`write`] is asked.
pub struct ProseWrite<'a> {
    /// The paper.
    pub options: ProseOptions,
    /// The most bytes of drawing the file may hold, counted as a print's is; at most [`MAX_PRINT_BYTES`].
    pub max_bytes: usize,
    /// Compress the content of the pages. Off, it is plain operators.
    pub compress: bool,
    /// Asked before each band, sheet and picture: false ends the writing.
    pub go_on: &'a dyn Fn() -> bool,
}

/// A finished file.
#[derive(Clone, Debug, PartialEq)]
pub struct ProsePdf {
    /// The PDF.
    pub bytes: Vec<u8>,
    /// Its number of pages.
    pub sheets: usize,
    /// What was left out or drawn by a stand-in in the pictures and the letters, by kind.
    pub skipped: Vec<Skipped>,
    /// The links of shapes of the pictures that are left out: to a heading the report does not hold, to an address no click follows, or past the most one picture may hold.
    pub links_dropped: usize,
}

/// Writes `report` as a PDF, its pictures drawn by `pictures`. The text is laid out in the faces of `db`. The renderer's print colour is put back as it was. Never panics: a bug in
/// drawing is an [`ExportError::Bug`], a panic in the writer an [`ExportError::Encode`], and nothing is written.
pub fn write(report: &Report, db: &FontDb, pictures: &mut Pictures<'_>, how: &ProseWrite<'_>) -> Result<ProsePdf, ExportError> {
    check_slots(report, pictures.sheets)?;
    let plan = plan(report, db, &how.options, how.go_on).map_err(refused)?;
    let kept_color = pictures.renderer.print_color();
    pictures.renderer.set_print_color(pictures.color);
    let written = pdf_write::guard(|| emit(report, db, pictures, how, &plan)).map_err(|Failure(e)| e);
    pictures.renderer.set_print_color(kept_color);
    written
}

/// The words for a slot of the report that has no drawing.
pub(super) fn missing(slot: u32, given: usize) -> ExportError {
    ExportError::Encode(format!("the report asks for picture {slot}, and there is no drawing for it among the {given} given"))
}

/// Every picture of the report has its drawing.
fn check_slots(report: &Report, drawings: &[Drawing]) -> Result<(), ExportError> {
    let without = report.blocks().iter().find_map(|block| match block {
        Block::Picture(picture) if usize::try_from(picture.slot).ok().and_then(|slot| drawings.get(slot)).is_none() => Some(picture.slot),
        _ => None,
    });
    without.map_or(Ok(()), |slot| Err(missing(slot, drawings.len())))
}

/// The words of a layout that was refused.
fn refused(error: ProseError) -> ExportError {
    match error {
        ProseError::Stopped => ExportError::Encode(error.to_string()),
        ProseError::TooManySheets { .. } | ProseError::TooMuchText { .. } => ExportError::TooLarge(error.to_string()),
    }
}

/// Writes the sheets that `plan` says, one page each.
fn emit(report: &Report, db: &FontDb, pictures: &mut Pictures<'_>, how: &ProseWrite<'_>, plan: &Plan) -> Result<ProsePdf, Failure> {
    let lang = lang_attr(report.lang.as_deref()).map(str::to_owned);
    let settings = krilla::SerializeSettings { compress_content_streams: how.compress, ..Default::default() };
    let mut writer = Writer::new_with_language(settings, metadata(report), lang.clone());
    let limit = how.max_bytes.min(MAX_PRINT_BYTES);
    let mut painter = Painter::new(report, pictures, &plan.places, u64::try_from(limit).unwrap_or(u64::MAX));
    write_sheets(report, db, how, plan, &mut writer, &mut painter)?;
    writer.document_mut().set_outline(bookmarks(report, &plan.places));
    let (tree, skipped, links_dropped) = painter.finish(lang);
    writer.document_mut().set_tag_tree(tree);
    let bytes = writer.finish()?;
    // What the count could not see (fonts, the file's own structure) is judged by the file, as a print's is.
    if bytes.len() > 2 * MAX_PRINT_BYTES {
        let words = format!("the report is {} bytes, past the {} a report may be", bytes.len(), size_in_words(2 * MAX_PRINT_BYTES as u64));
        return Err(ExportError::TooLarge(words).into());
    }
    Ok(ProsePdf { bytes, sheets: plan.sheets, skipped, links_dropped })
}

/// Lays the sheets out and paints each as it is made.
fn write_sheets(
    report: &Report,
    db: &FontDb,
    how: &ProseWrite<'_>,
    plan: &Plan,
    writer: &mut Writer,
    painter: &mut Painter<'_, '_>,
) -> Result<(), ExportError> {
    let deadline = Instant::now().checked_add(MAX_PRINT_TIME);
    let mut failed = None;
    let given = sheets(report, db, &how.options, plan, how.go_on, &mut |sheet| {
        let painted = if past(deadline) {
            Err(ExportError::TooLarge(format!("the report took more than {} seconds", MAX_PRINT_TIME.as_secs())))
        } else {
            painter.sheet(writer, &sheet, plan.sheets)
        };
        painted.map_err(|error| {
            failed = Some(error);
            ProseError::Stopped
        })
    });
    match failed {
        Some(error) => Err(error),
        None => given.map_err(refused),
    }
}

/// Whether `deadline` has passed.
fn past(deadline: Option<Instant>) -> bool {
    deadline.is_some_and(|deadline| Instant::now() > deadline)
}

/// What the file says about itself: the report's title and author, this program, and no date.
fn metadata(report: &Report) -> Metadata {
    Metadata {
        creator: "DiaCraft".to_owned(),
        producer: "DiaCraft".to_owned(),
        title: held(&report.title),
        // The line under the title that a report has is its author.
        authors: report.facts.first().and_then(|(_, value)| held(value)).into_iter().collect(),
        ..Metadata::default()
    }
}

/// `text` as the file's own words hold it, without the characters that XML cannot hold; `None` when nothing but white space is left.
fn held(text: &str) -> Option<String> {
    let held: String = text.chars().filter(|c| !c.is_control() || matches!(c, '\t' | '\n' | '\r')).collect();
    (!held.trim().is_empty()).then_some(held)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/write/tests.rs"]
mod tests;

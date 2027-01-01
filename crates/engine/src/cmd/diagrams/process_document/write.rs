//! A process report made into the bytes of its file: the web page, the PDF or the Word document, in colour or in greys, within 256 MiB and ten minutes.

use std::time::Duration;

use diacraft_doc::Document;
use diacraft_pdf::prose::{self, Paper as SheetPaper, ProseOptions, ProseWrite, ShapeLinks};
use diacraft_render::Skipped;
use diacraft_render::print::{PrintColor, Sheet};
use diacraft_report::html;
use web_time::Instant;

use super::kind::Kind;
use crate::cmd::file::export_renderer;
use crate::error::{Result, failed};
#[cfg(not(target_arch = "wasm32"))]
use crate::process_doc::WordPictures;
use crate::process_doc::{Made, Options, PagePictures, Paper};

/// The most bytes the file may have.
const MAX_BYTES: usize = 256 << 20;

/// The longest a process document may take.
const MAX_TIME: Duration = Duration::from_secs(600);

/// What was written.
pub(super) struct Written {
    pub(super) bytes: Vec<u8>,
    /// The number of sheets of a PDF.
    pub(super) sheets: Option<usize>,
    /// What the pictures left out or drew by a stand-in.
    pub(super) skipped: Vec<Skipped>,
    /// The links from shapes of a PDF's pictures that are left out.
    pub(super) links_dropped: usize,
}

/// The file of the type `kind` that holds `made`, the report of `doc` under the choices `options`. A file that would be too large, or take too long, is refused in words.
pub(super) fn file(cmd: &str, doc: &Document, made: &Made, kind: Kind, options: &Options) -> Result<Written> {
    let deadline = Instant::now().checked_add(MAX_TIME);
    let go_on = move || deadline.is_none_or(|deadline| Instant::now() <= deadline);
    let color = if options.black_and_white == Some(true) { PrintColor::Grayscale } else { PrintColor::Color };
    let written = match kind {
        Kind::Html => web_page(cmd, doc, made, color, &go_on),
        Kind::Pdf => pdf(cmd, doc, made, color, options, &go_on),
        Kind::Docx => word_document(cmd, doc, made, color, options, &go_on),
    };
    if !go_on() {
        return Err(failed(cmd, format!("the process document took more than {} minutes and was stopped", MAX_TIME.as_secs() / 60)));
    }
    let written = written?;
    if written.bytes.len() > MAX_BYTES {
        let words = format!(
            crate::said!("the process document is larger than {most} MiB, the most it may be: leave out some of its pages or elements"),
            most = MAX_BYTES >> 20
        );
        return Err(failed(cmd, words));
    }
    Ok(written)
}

fn web_page(cmd: &str, doc: &Document, made: &Made, color: PrintColor, go_on: &dyn Fn() -> bool) -> Result<Written> {
    let mut renderer = export_renderer();
    let mut pictures = PagePictures { renderer: &mut renderer, doc, pictures: &made.pictures, color, skipped: Vec::new() };
    let bounds = html::Options { max_bytes: MAX_BYTES, go_on };
    let bytes = html::write(&made.report, &mut pictures, &bounds).map_err(|e| failed(cmd, format!("the web page could not be written: {e}")))?;
    Ok(Written { bytes, sheets: None, skipped: pictures.skipped, links_dropped: 0 })
}

fn pdf(cmd: &str, doc: &Document, made: &Made, color: PrintColor, options: &Options, go_on: &dyn Fn() -> bool) -> Result<Written> {
    let paper = match paper_of(doc, options) {
        Paper::Letter => SheetPaper::Letter,
        Paper::A4 => SheetPaper::A4,
    };
    let mut renderer = export_renderer();
    let drawings: Vec<Sheet> = made.pictures.iter().map(|picture| picture.sheet.clone()).collect();
    let mut links = ShapeLinks::new();
    made.pictures.iter().for_each(|picture| links.add_all(&picture.shape_links));
    let mut pictures = prose::Pictures { renderer: &mut renderer, doc, sheets: &drawings, color, links: &links };
    let how = ProseWrite { options: ProseOptions { paper, ..ProseOptions::default() }, max_bytes: MAX_BYTES, compress: true, go_on };
    let fonts = crate::measure::renderer_fonts();
    let written = prose::write(&made.report, &fonts, &mut pictures, &how).map_err(|e| failed(cmd, format!("the PDF could not be written: {e}")))?;
    Ok(Written { bytes: written.bytes, sheets: Some(written.sheets), skipped: written.skipped, links_dropped: written.links_dropped })
}

/// The paper chosen, else the one the drawing's units say.
fn paper_of(doc: &Document, options: &Options) -> Paper {
    options.paper.or(Options::defaults(doc).paper).unwrap_or(Paper::A4)
}

/// The Word document. It holds pictures as PNG, each drawn when the writer comes to it.
#[cfg(not(target_arch = "wasm32"))]
fn word_document(cmd: &str, doc: &Document, made: &Made, color: PrintColor, options: &Options, go_on: &dyn Fn() -> bool) -> Result<Written> {
    let paper = match paper_of(doc, options) {
        Paper::Letter => diacraft_docx::Paper::Letter,
        Paper::A4 => diacraft_docx::Paper::A4,
    };
    let mut renderer = export_renderer();
    renderer.set_print_color(color);
    let mut pictures = WordPictures { renderer: &mut renderer, doc, pictures: &made.pictures, skipped: Vec::new() };
    let how = diacraft_docx::Options { paper, max_bytes: MAX_BYTES, go_on };
    let bytes = diacraft_docx::write(&made.report, &mut pictures, &how)
        .map_err(|e| failed(cmd, format!("the process document could not be written: {e}")))?;
    Ok(Written { bytes, sheets: None, skipped: pictures.skipped, links_dropped: 0 })
}

/// Never reached: the web module writes no Word document, and `Kind::of` names none.
#[cfg(target_arch = "wasm32")]
fn word_document(cmd: &str, _: &Document, _: &Made, _: PrintColor, _: &Options, _: &dyn Fn() -> bool) -> Result<Written> {
    Err(failed(cmd, crate::process_doc::NO_WORD_HERE))
}

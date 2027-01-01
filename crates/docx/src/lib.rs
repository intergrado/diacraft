//! A report of headings, text, lists, tables and pictures written as a Word document.
//!
//! The way of it: the report becomes the flow of the shared text engine, the flow becomes a document of the shared Word model, and what a flow cannot say (the fonts, the numbers
//! of the headings, the rows that stay whole, the page numbers) is put on the document. The crate knows nothing of a drawing. The same report gives the same bytes: the file
//! holds no date.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod bookmarks;
mod contents;
mod error;
mod flow;
mod lists;
mod numbering;
mod options;
mod pictures;
mod runs;
mod sections;
mod styles;
mod tables;

pub use error::Error;
pub use options::{MAX_FILE_BYTES, Options, Paper};
pub use pictures::PngPictures;

use diacraft_report::{Outline, Report};

/// The name the file gives as the program that made it.
const APPLICATION: &str = "DiaCraft";

/// The report as a `.docx` file. Pictures are asked for one at a time, in the order of the report, and `go_on` is asked before each.
pub fn write(report: &Report, pictures: &mut dyn PngPictures, options: &Options<'_>) -> Result<Vec<u8>, Error> {
    // The shared writer names itself until it is told; only the first name of a process counts.
    craft_docx::set_application_name(APPLICATION);
    options.check_go_on()?;
    let built = flow::build(report, &Outline::of(report), pictures, options)?;
    let mut document = craft_flow::to_doc_in(&built.flow, built.last_section);
    styles::apply(&mut document, report.lang.as_deref());
    numbering::number_headings(&mut document, &built.headings)?;
    tables::keep_whole(&mut document, &built.whole_rows);
    sections::number_pages(&mut document)?;
    options.check_go_on()?;
    let bytes = craft_docx::write(&document).map_err(|error| Error::Word(error.to_string()))?;
    if bytes.len() > options.most_bytes() { Err(Error::TooLarge) } else { Ok(bytes) }
}

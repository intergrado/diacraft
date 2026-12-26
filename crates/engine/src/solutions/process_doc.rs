//! The process report of a drawing: what it tells of its BPMN pages, in the order the process flows, as the neutral report every writer takes.
//!
//! [`build`] makes the report and the list of its pictures. It writes no file and changes nothing. The web page is written by `diacraft_report::html`, which asks [`PagePictures`] for
//! each picture, the PDF by `diacraft_pdf::prose`, which draws the same sheets, and the Word document by `diacraft_docx`, which asks `WordPictures` for each picture as PNG.
//!
//! * `options`: the choices, and the record of them that the drawing keeps.
//! * `words`: the report's own words.
//! * `content`: the whole report; `page`, `element`, `flows`, `notes`, `plain` and `resources`: its chapters and tables.
//! * `page_read`, `tree`, `hidden`, `roles`: what is read of a page, and what of it is told.
//! * `drawn`, `pictures`, `word`: the pictures, `word` for the Word document alone, which the web module does not write.
//! * `draft`, `counts`: the report while it is written, and what it tells in numbers.
//! * `listing`: the pages of a drawing and the choices a report would take, as a card and a program read them.

mod content;
mod counts;
mod draft;
mod drawn;
mod element;
mod flows;
mod hidden;
mod listing;
mod notes;
mod options;
mod page;
mod page_read;
mod pictures;
mod plain;
mod resources;
mod roles;
mod tree;
#[cfg(not(target_arch = "wasm32"))]
mod word;
mod words;

pub use content::build;
pub use counts::{Counts, PageCount};
pub use listing::{ListedPage, listed_pages, resolved};
pub use options::{Kinds, Options, Order, Pages, Paper};
pub use pictures::{PagePictures, PictureOf};
pub use words::{Label, Words};

use diacraft_report::Report;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use word::WordPictures;

/// The endings a file's name gives the type of a report by, in any letter case, each with the word for the type. The first ending of a type is the one a dialog offers. Which of
/// them this build writes, [`file_endings`] says.
pub const FILE_ENDINGS: [(&str, &str); 4] = [("html", "html"), ("htm", "html"), ("pdf", "pdf"), ("docx", "docx")];

/// Whether this build writes a Word document: the web module does not hold the writer of Word files.
pub const WRITES_WORD: bool = cfg!(not(target_arch = "wasm32"));

/// What a Word document is refused with where this build does not write one.
pub const NO_WORD_HERE: &str = "The browser version writes a process document as a web page or a PDF. The desktop version writes Word too.";

/// A report that is made and not yet written.
#[derive(Clone, Debug)]
pub struct Made {
    /// The report, for any writer.
    pub report: Report,
    /// Its pictures: the picture of the slot `n` is the one at `n`.
    pub pictures: Vec<PictureOf>,
    /// What it tells, in numbers.
    pub counts: Counts,
}

/// The endings of the types this build writes, in the order a card offers the types: one type for each word.
pub fn file_endings() -> impl Iterator<Item = (&'static str, &'static str)> {
    FILE_ENDINGS.into_iter().filter(|(_, word)| WRITES_WORD || *word != "docx")
}

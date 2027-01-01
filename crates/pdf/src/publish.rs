//! A PDF of several pages of a drawing, with its links, a contents list and its properties.
//!
//! [`publish`] writes one PDF page for each [`PublishPage`], as large as the page's own sheet (`diacraft_render::print`), drawn as a print
//! draws it: layers by their Print cell, non-printing shapes left out, no paper. A linked shape gets a link annotation over the box of what it
//! draws (`target/labels.rs`), the contents list has a line for each page, and the properties go into the information dictionary and the XMP. With tags the file
//! has a structure tree: a part for each page, a figure for each shape with alt text and a paragraph for the words of each other shape (`target/marks.rs`).
//! An archive file is PDF/A-2, checked by the writer (`publish/archive.rs`), and a file of minimum size has smaller pictures (`publish/smaller.rs`).
//! Past `MAX_PRINT_TIME` or the bytes of [`PublishOptions::max_bytes`] it fails in words that name the page it
//! came to, and gives nothing.

mod archive;
mod contents;
mod dates;
mod file_writer;
mod information;
mod links;
mod photograph;
mod shrunk;
pub(crate) mod smaller;
pub(crate) mod tags;

pub use archive::ArchiveLevel;

use std::collections::BTreeMap;

use craft_pdf::write;
use diacraft_doc::Document;
use diacraft_render::export::{ExportError, TextMode};
use diacraft_render::print::{MAX_PAGES_PER_JOB, PrintColor, Sheet};
use diacraft_render::{Renderer, Skipped};
use web_time::Instant;

use crate::Failure;
use crate::print::{MAX_PRINT_BYTES, MAX_PRINT_TIME};
use crate::target::Pictures;
use file_writer::FileWriter;

/// What [`publish`] is asked.
#[derive(Clone, Debug, PartialEq)]
pub struct PublishOptions {
    /// The one entry of the contents list, over a line for each page: the drawing's name as the window shows it.
    pub contents: String,
    /// The drawing's title, subject, keywords and author. `None`: the file holds none of the four.
    pub properties: Option<Properties>,
    pub links: Links,
    /// What each link says to a reader that reads aloud, where it has a description: used with `tags`. Any other link says its address or the name of its page.
    pub link_words: LinkWords,
    pub text: TextMode,
    /// Write an archive file (PDF/A-2): it holds a title and the drawing's dates whatever `properties` says, and [`Published::archive`] says its level.
    pub archive: bool,
    /// Write the document's structure for reading aloud.
    pub tags: bool,
    /// Write every colour that is not white as black; how see-through each is stays.
    pub all_black: bool,
    /// Make the file small: a picture of more than 150 pixels to the inch where it is drawn is made smaller, and a photograph is a JPEG. Lines and letters are as they are without it, and the file
    /// is never larger.
    pub smallest: bool,
    /// The document's language, as a tag such as `en-US`. `None`: the one the drawing states, and none when it states none.
    pub language: Option<String>,
    /// Compress the pages' content. Off, the content is plain operators: for looking at a file, and for the tests.
    pub compress: bool,
    /// The most bytes of drawing the file may hold, counted as a print's are; at most `MAX_PRINT_BYTES`.
    pub max_bytes: usize,
}

/// One page of the file.
#[derive(Clone, Debug, PartialEq)]
pub struct PublishPage {
    /// What the page shows and how large it is: a picture sheet of [`diacraft_render::print`].
    pub sheet: Sheet,
    /// The page's line in the contents list.
    pub name: String,
}

/// The drawing's properties as a person typed them. An empty one, or one of white space only, is left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Properties {
    pub title: String,
    pub subject: String,
    /// One text, not cut at its commas.
    pub keywords: String,
    pub author: String,
}

/// Where a linked shape goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkTo {
    /// A page of the drawing, by `ID`.
    Page(u32),
    /// A web or mail address.
    Address(String),
    /// A link the drawing holds that no file may follow: it is counted as left out.
    Refused,
}

/// A finished file.
#[derive(Clone, Debug, PartialEq)]
pub struct Published {
    pub bytes: Vec<u8>,
    pub pages: usize,
    /// What was left out or drawn by a stand-in, summed over the pages, as an export's list is.
    pub skipped: Vec<Skipped>,
    /// The link annotations written.
    pub links_written: usize,
    /// The linked shapes, once on each page that walks them, whose link the file does not hold.
    pub links_left_out: usize,
    /// The level of an archive file; `None` for a file that is no archive. One asked for with tags is [`ArchiveLevel::Basic`] when its language is not known.
    pub archive: Option<ArchiveLevel>,
}

/// The link of each linked shape, by the `ID` of the page that holds the shape and the shape's own.
pub type Links = BTreeMap<(u32, u32), LinkTo>;

/// The descriptions of the links that have one, by the same two numbers.
pub type LinkWords = BTreeMap<(u32, u32), String>;

impl Default for PublishOptions {
    fn default() -> PublishOptions {
        PublishOptions {
            contents: String::new(),
            properties: None,
            links: Links::new(),
            link_words: LinkWords::new(),
            text: TextMode::AsText,
            archive: false,
            tags: false,
            all_black: false,
            smallest: false,
            language: None,
            compress: true,
            max_bytes: MAX_PRINT_BYTES,
        }
    }
}

/// Writes `pages` of `doc` as one PDF, drawn with `renderer` (which holds the fonts the text is laid out in). The renderer's limits, paper,
/// mode and print colour are put back as they were. Never panics: a bug in drawing is an [`ExportError::Bug`], a panic in the writer is an
/// [`ExportError::Encode`], and nothing is given.
pub fn publish(renderer: &mut Renderer, doc: &Document, pages: &[PublishPage], options: &PublishOptions) -> Result<Published, ExportError> {
    check(pages)?;
    let kept_color = renderer.print_color();
    renderer.set_print_color(if options.all_black { PrintColor::Black } else { PrintColor::Color });
    let written = write::guard(|| write_files(renderer, doc, pages, options)).map_err(|Failure(e)| e);
    renderer.set_print_color(kept_color);
    written
}

/// Writes the file, and in minimum size writes it again with smaller pictures and gives the smaller of the two. When the time or the bytes do not suffice for the second, the first is the file.
fn write_files(renderer: &mut Renderer, doc: &Document, pages: &[PublishPage], options: &PublishOptions) -> Result<Published, Failure> {
    let deadline = Instant::now() + MAX_PRINT_TIME;
    let pictures = Pictures::published(options.archive, options.smallest);
    let (standard, pictures) = FileWriter::new(renderer, doc, options, pages, (pictures, deadline)).write()?;
    let Some(pictures) = pictures.for_second_file() else { return Ok(standard) };
    match FileWriter::new(renderer, doc, options, pages, (pictures, deadline)).write() {
        Ok((small, _)) if small.bytes.len() < standard.bytes.len() => Ok(small),
        Ok(_) | Err(Failure(ExportError::TooLarge(_))) => Ok(standard),
        Err(failure) => Err(failure),
    }
}

/// Refuses what cannot be published before anything is drawn.
fn check(pages: &[PublishPage]) -> Result<(), ExportError> {
    if pages.is_empty() {
        return Err(ExportError::Encode("there are no pages to publish".to_owned()));
    }
    if pages.len() > MAX_PAGES_PER_JOB {
        return Err(ExportError::TooLarge(format!("{} pages, past the {MAX_PAGES_PER_JOB} one file may hold", pages.len())));
    }
    Ok(())
}

//! Data another program put on the system clipboard, read and checked (what each
//! kind becomes and when a format is refused are `docs/commands/clipboard.md` "Another program's data").
//!
//! A window hands [`read`] the bytes of one format, with its [`Kind`]; [`read`] gives what a paste inserts ([`External`]), says that this format
//! holds nothing to paste, passes it over ([`Read::Skipped`]), says that it waits for a stencil's file ([`Read::Waits`], in the browser alone), or
//! refuses it in words, which ends the paste. It runs on the clipboard's own thread,
//! never on a window's: pictures are decoded and re-encoded there and files are read there. The insertion is `edit.paste_external`
//! (`draw/copy/external.rs`): one undo step, nothing of it on a refusal. Each kind has its reader (`svg`, `drawio`, `scene`, `mermaid`, `html`,
//! `files`) and its budget ([`Kind::cap`]).

pub(crate) mod bitmap;
mod drawio;
mod files;
mod first_page;
mod html;
mod kind;
mod mermaid;
mod rtf;
mod scene;
mod svg;
mod text;
mod words;

pub use drawio::MAX_DRAWIO_BYTES;
pub use files::{FileSet, MAX_FILE_BYTES, MAX_FILES, PastedFile, list_paths};
pub use html::LABELLED_PICTURE_MARK;
pub use kind::{Kind, MAX_MARKUP_BYTES, MAX_SVG_BYTES, MAX_TEXT_BYTES};
pub use scene::{MAX_SCENE_BYTES, is_scene};
pub use svg::{PAGE_PICTURE_ATTRIBUTE, is_page_picture, mark_page_picture};
pub use words::Span;

use files::MAX_LIST_BYTES;
use std::sync::Arc;

use crate::draw::pictures::Info;
use crate::stencil::store::rows;

/// A picture to insert: its bytes as the drawing is to hold them, and what their header says.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub bytes: Arc<[u8]>,
    pub info: Info,
}

/// What a paste inserts.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    Picture(Picture),
    /// Text with LF line ends, not empty, within [`MAX_TEXT_CHARS`](crate::draw::MAX_TEXT_CHARS).
    Text(Arc<str>),
    /// Shapes read from an SVG, in the shapes format of the clipboard, pasted as a copy of another drawing's.
    Shapes(Arc<[u8]>),
    Files(FileSet),
}

/// What was read of another program's data, for `edit.paste_external`.
#[derive(Clone, Debug, PartialEq)]
pub struct External {
    pub content: Content,
    /// What was left out or changed, in words.
    pub notes: Vec<String>,
    /// The formats of the characters and paragraphs of [`Content::Text`], empty for plain words and for every other content.
    pub formats: Vec<Span>,
}

/// What a read of one format gave.
#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    Content(Box<External>),
    /// Nothing to paste in it, and why when there is something to say.
    Nothing(Option<String>),
    /// It cannot be pasted in the form a paste makes of this kind (an SVG with content that has no editable form): the next format is tried, and these words,
    /// which hold none of the data, are said when none is pasted.
    Skipped(String),
    /// A diagram's library shapes need these stencils, whose files the browser has not got yet: they are asked for and nothing is made. The caller reads the same bytes again
    /// once every one is ready or failed. Only where files are fetched ([`crate::stencil::store::Provider::Fetched`]).
    Waits(Vec<&'static str>),
}

// A size is never NaN: it is worked out from whole numbers.
impl Eq for External {}

/// Reads `bytes`, one format of `kind`, within its budgets. An `Err` is a refusal, in words that hold none of the data.
pub fn read(kind: Kind, bytes: &[u8]) -> Result<Read, String> {
    if let Some(done) = settled(kind, bytes)? {
        return Ok(done);
    }
    match kind {
        Kind::Svg => svg::read(bytes),
        Kind::Emf | Kind::Wmf | Kind::Png | Kind::Bmp | Kind::Jpeg | Kind::Gif => bitmap::as_is(kind, bytes),
        Kind::Dib => bitmap::dib(bytes),
        Kind::Tiff => bitmap::tiff(bytes),
        Kind::CfHtml => html::cf_html(bytes),
        Kind::Html => html::document(bytes),
        Kind::Rtf => rtf::read(bytes),
        Kind::Text => text::read(bytes),
        Kind::DropFiles => files::drop_files(bytes),
        Kind::UriList => files::uri_list(bytes),
    }
}

/// [`read`] of the text of a clipboard for a person who chose the text itself (Paste Special): a diagram is still its shapes, and a scene and a Mermaid diagram are
/// the words they are.
pub fn read_words(bytes: &[u8]) -> Result<Read, String> {
    match settled(Kind::Text, bytes)? {
        Some(done) => Ok(done),
        None => text::read_words(bytes),
    }
}

/// [`read`] of a list of files for Paste as Hyperlink, which links to the first of them: its address as a text, with no file opened.
pub fn read_first_address(kind: Kind, bytes: &[u8]) -> Result<Read, String> {
    if let Some(done) = settled(kind, bytes)? {
        return Ok(done);
    }
    let none = || Read::Nothing(Some(crate::said!("the list names no file a link can go to").to_owned()));
    Ok(files::first_address(kind, bytes)?.map_or_else(none, |address| content(Content::Text(Arc::from(address)))))
}

/// What the read of a diagram answers in the browser while the rows of the stencils' masters are not here: its shapes are instances of masters, so it waits for them.
fn waits_for_rows() -> Option<Read> {
    rows::needed().err().map(|waits| Read::Waits(vec![waits.stencil]))
}

/// What no reader is asked about: bytes past the cap of their kind, refused, and no bytes, nothing to paste.
fn settled(kind: Kind, bytes: &[u8]) -> Result<Option<Read>, String> {
    if bytes.len() > kind.cap() {
        return Err(format!("what the clipboard holds as “{}” is larger than the {} MiB a paste takes", kind.word(), kind.cap() / (1024 * 1024)));
    }
    Ok(bytes.is_empty().then_some(Read::Nothing(None)))
}

/// A read that gave content, with no note.
fn content(content: Content) -> Read {
    Read::Content(Box::new(External { content, notes: Vec::new(), formats: Vec::new() }))
}

/// The words with their formats that a reader of rich text or HTML made.
fn words_read(made: words::Made) -> Read {
    let mut notes = Vec::new();
    if made.cut {
        notes.push(format!("the words change their format more than {} times, so they are pasted plain", words::MAX_SPANS));
    }
    if made.left_out {
        notes.push("a picture or an address in the text was left out".to_owned());
    }
    Read::Content(Box::new(External { content: Content::Text(Arc::from(made.text)), notes, formats: made.spans }))
}

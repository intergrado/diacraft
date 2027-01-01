//! What a read makes of each shape of the pages: all of it, its facts alone, or its number alone.
//!
//! A plain read keeps every shape. A save that holds the drawing asks for less of the file it is spliced into: a [`Choose`] says what is made of each shape at the top level of a page. **A group
//! decides for its members**, whatever is asked for them, since its box is made of all of them. The numbers of the shapes do not depend on the scope: the first pass over a page sees every element.
//!
//! **What a noted shape cost stays spent.** It counts against [`Limits::max_items`] as a kept one does, so that no file is walked further than a plain read walks it. Its memory alone is given back.

mod page_notes;

use diacraft_doc::Document;

use super::Reader;
use super::elements::table;
use super::parts::Taking;
use crate::error::OdgError;
use crate::index::PageSource;
use crate::limits::Limits;
use crate::report::ReadReport;
pub(crate) use page_notes::PageNotes;

/// What a read makes of a shape at the top level of a page, and of all that is in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    /// Its shapes take their numbers and keep their `ID`s, and are counted as what they are. Nothing is built.
    Skip,
    /// It is built as in a plain read, the index and the page's [`PageNotes`] take what they hold of it, and it is let go of before the next one is read.
    Note,
    /// It is built as in a plain read and told to the index so. No more of it goes into the drawing than what a save asks of a shape whose page the save before made
    /// ([`crate::write::save::bare_shape`]), and where it stands only when `places` says so.
    Bare { places: bool },
    /// It goes into the drawing.
    Keep,
}

/// The scope of one read, and what the read noted.
#[derive(Default)]
pub(crate) struct Scoped<'c> {
    /// `None` for a plain read.
    choose: Option<Choose<'c>>,
    pages: Vec<PageNotes>,
    /// What a read in parts makes of the shapes ([`parts`](super::parts)).
    taking: Option<Box<Taking<'c>>>,
    /// The tables of the drawing (`elements/table.rs`).
    pub(crate) tables: table::Collected,
}

/// Says what a read makes of the shape element at the top level of the page with this ordinal (from 1, in document order).
pub(crate) type Choose<'c> = &'c dyn Fn(PageSource, u32) -> Scope;

impl<'c> Scoped<'c> {
    /// The scope of a read whose shapes `taking` takes.
    pub(in crate::read) fn in_parts(taking: Taking<'c>) -> Scoped<'c> {
        Scoped { taking: Some(Box::new(taking)), ..Scoped::default() }
    }

    /// What takes the shapes of a read in parts.
    pub(in crate::read) fn taking(&mut self) -> &mut Option<Box<Taking<'c>>> {
        &mut self.taking
    }

    /// What the read makes of the element with the ordinal `ordinal` at the top level of the page `source`.
    pub(in crate::read) fn of(&self, source: PageSource, ordinal: u32) -> Scope {
        self.choose.map_or(Scope::Keep, |choose| choose(source, ordinal))
    }

    /// The shapes of a page have been read, and `notes` were taken of them. A plain read takes none.
    pub(in crate::read) fn page_read(&mut self, notes: PageNotes) {
        if self.choose.is_some() {
            self.pages.push(notes);
        }
    }
}

/// Reads the drawing in `bytes` within `limits` as [`super::read_unscaled_partial`] does, the shapes that stand for members left to a master among the members of their groups
/// ([`crate::members::from_master`]), and makes of each shape what `choose` says. Gives the drawing of the shapes kept, the report, whose index says
/// of a noted shape all that a plain read says and of a skipped one its number, and the notes of each page in the order the pages were read.
pub(crate) fn read_scoped(bytes: &[u8], limits: &Limits, choose: Choose<'_>) -> (Result<Document, OdgError>, ReadReport, Vec<PageNotes>) {
    let mut reader = Reader::new(limits);
    reader.scope = Scoped { choose: Some(choose), ..Scoped::default() };
    let (read, report) = super::read_by(&mut reader, bytes);
    (read, report, reader.scope.pages)
}

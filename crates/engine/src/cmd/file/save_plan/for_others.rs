//! What a VSDX file says to other programs alone: which entry of the theme light words on a dark fill have, where the items of a list begin and which way they go,
//! that a group that keeps words of its own takes the typing, and Windows metafiles in the form such a file has.

use std::borrow::Cow;

use diacraft_doc::Document;
use diacraft_vsdx::AddedCells;

use super::inputs::Inputs;
use super::writer_doc::WriterDoc;
use crate::across::{group_words, list_heads, theme_words, windows_metafiles};
use crate::error::Result;

/// What a save gave the copy that is written, which a drawing that takes over what the file reads as does without.
#[derive(Debug, Default)]
pub(super) struct ForOthers {
    /// The cells that say the colour of words.
    words: AddedCells,
    /// The cells that let a group keep its own words.
    typing: AddedCells,
    /// The pictures as the drawing has them.
    pictures: windows_metafiles::Originals,
}

impl ForOthers {
    /// Gives `to_write` what it needs. `holds_pages`: the file is no stencil, whose masters wait for a page and its theme. `is_save_as`: a Save As, which writes every page anew where a
    /// group's own words are concerned.
    pub(super) fn give(to_write: &mut WriterDoc, inputs: &Inputs, holds_pages: bool, is_save_as: bool) -> Result<ForOthers> {
        let file = inputs.file();
        let mut given = ForOthers::default();
        if holds_pages {
            to_write.change(|doc| {
                let Some((with, cells)) = theme_words::put_in(doc, file) else { return Ok(Cow::Borrowed(doc)) };
                given.words = cells;
                Ok(Cow::Owned(with))
            })?;
        }
        to_write.change(|doc| {
            // An opening takes these off again (`without_what_is_the_files`), so nothing is noted.
            Ok(list_heads::put_in(doc, file).map_or(Cow::Borrowed(doc), Cow::Owned))
        })?;
        to_write.change(|doc| {
            let Some((with, cells)) = group_words::put_in(doc, file.filter(|_| !is_save_as)) else { return Ok(Cow::Borrowed(doc)) };
            given.typing = cells;
            Ok(Cow::Owned(with))
        })?;
        to_write.change(|doc| {
            let Some((with, originals)) = windows_metafiles::for_vsdx(doc, file) else { return Ok(Cow::Borrowed(doc)) };
            given.pictures = originals;
            Ok(Cow::Owned(with))
        })?;
        Ok(given)
    }

    /// `read`, what the written file reads as, as the drawing in the window has it.
    pub(super) fn taken_off(&self, read: Document) -> Document {
        let read = self.words.taken_back(&read).unwrap_or(read);
        let read = self.typing.taken_back(&read).unwrap_or(read);
        self.pictures.put_back(&read).unwrap_or(read)
    }
}

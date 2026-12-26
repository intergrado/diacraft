//! A part that is written from the bytes it had and the elements that changed.

use std::ops::Range;

use diacraft_opc::xml::{El, write_element};

use super::tags::Tags;
use crate::write::{R, WriteError};

/// A part that is written from the bytes it had and the elements that changed. It holds the text written so far and no element.
pub(super) struct SpliceOut<'b> {
    part: &'b str,
    held: &'b [u8],
    out: Vec<u8>,
}

impl<'b> SpliceOut<'b> {
    /// Starts the part `part`, whose bytes are `held`.
    pub(super) fn begin(part: &'b str, held: &'b [u8]) -> R<SpliceOut<'b>> {
        let mut made = SpliceOut { part, held, out: Vec::new() };
        made.make_room(held.len())?;
        Ok(made)
    }

    /// The name of the part.
    pub(super) fn part(&self) -> &'b str {
        self.part
    }

    /// The bytes that the part had at `place`.
    pub(super) fn held(&self, place: Range<usize>) -> R<&'b [u8]> {
        self.held.get(place).ok_or(WriteError::Mismatch("a place of a part is not in the part"))
    }

    /// Copies the bytes that the part had at `place`.
    pub(super) fn copy(&mut self, place: Range<usize>) -> R<()> {
        let held = self.held(place)?;
        self.push(held)
    }

    /// Writes `el`, with everything in it.
    pub(super) fn put(&mut self, el: &El) -> R<()> {
        let text = self.text_of(el)?;
        crate::work::part_text(self.out.capacity());
        self.push(&text)
    }

    /// Writes `el`, which the part had at `place`, once `change` has changed it. The part keeps its own bytes when `change` leaves the element as it was: two models can differ in what no element says.
    pub(super) fn put_changed(&mut self, place: Range<usize>, el: &mut El, change: impl FnOnce(&mut El) -> R<()>) -> R<()> {
        let before = self.text_of(el)?;
        change(el)?;
        let after = self.text_of(el)?;
        crate::work::part_text(self.out.capacity());
        if after == before { self.copy(place) } else { self.push(&after) }
    }

    /// Writes the start tag of `tags` as the part had it, with `more` after its attributes. `filled` says that something is written into the element: one that was a single tag is then opened.
    pub(super) fn open(&mut self, tags: &Tags, more: &str, filled: bool) -> R<()> {
        let end: &[u8] = if tags.is_one_tag() { b"/>" } else { b">" };
        let tag = self.held(tags.start.clone())?.strip_suffix(end).ok_or(WriteError::Mismatch("a place of a part is not that of a tag"))?;
        self.push(tag)?;
        self.push(more.as_bytes())?;
        self.push(if filled { b">" } else { end })
    }

    /// Writes the end tag of `tags` as the part had it, or makes the one of a single tag that was opened because it is `filled`.
    pub(super) fn close(&mut self, tags: &Tags, filled: bool) -> R<()> {
        if tags.is_one_tag() && filled { self.end_tag(&tags.head.name) } else { self.copy(tags.end.clone()) }
    }

    /// Writes the start tag of an element of the name `name` with no attributes.
    pub(super) fn start_tag(&mut self, name: &str) -> R<()> {
        self.push(b"<")?;
        self.push(name.as_bytes())?;
        self.push(b">")
    }

    /// Writes the end tag of an element of the name `name`.
    pub(super) fn end_tag(&mut self, name: &str) -> R<()> {
        self.push(b"</")?;
        self.push(name.as_bytes())?;
        self.push(b">")
    }

    /// Ends the part: → its text.
    pub(super) fn finish(self) -> Vec<u8> {
        self.out
    }

    /// The text of `el`.
    fn text_of(&self, el: &El) -> R<Vec<u8>> {
        let mut text = Vec::new();
        write_element(&mut text, el).map_err(|error| WriteError::Xml { part: self.part.to_owned(), error })?;
        Ok(text)
    }

    fn push(&mut self, text: &[u8]) -> R<()> {
        self.make_room(text.len())?;
        self.out.extend_from_slice(text);
        Ok(())
    }

    /// Makes room for `more` bytes, and for an eighth of the text beside them, so that a part that grows is not copied for each piece and its text does not take twice its size.
    fn make_room(&mut self, more: usize) -> R<()> {
        if self.out.capacity().saturating_sub(self.out.len()) >= more {
            return Ok(());
        }
        let room = more.max(self.out.len() / 8);
        self.out.try_reserve_exact(room).map_err(|_| WriteError::Limit("the parts to patch do not fit in memory"))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/vsdx/src/write/trees/splice/splice_out/tests.rs"]
mod tests;

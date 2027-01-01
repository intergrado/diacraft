//! What the one read of the file says of the shapes of a page, asked by the `ID`s of the page that the model is compared with.
//!
//! A read numbers a shape by its place on the page where no data gives it a number. **A page that a save of the session made or changed is compared as the model had it**, with the model's own `ID`s: once
//! a shape before another was taken out of the file, the two number the other apart. The elements are the same, so what the read says of a shape is found by the ordinal of its element.

use std::collections::HashMap;

use crate::ext::fingerprint::{Key, WordsFps};
use crate::ext::tier3::Natives;
use crate::index::PageShapes;
use crate::read::styling::words::MarkupWords;
use crate::write::WriteWork;

/// The entry that the read of the file gave a page, with the `ID` that it has for each shape of the page compared with.
pub(in crate::write::changes::compare) struct InFile<'a> {
    page: &'a PageShapes,
    /// The `ID` the read gave each shape that has another in the page compared with; `None` for one that it found no shape for.
    read_as: HashMap<u32, Option<u32>>,
}

impl<'a> InFile<'a> {
    /// The entry of a page that is compared as it was read.
    pub(in crate::write::changes::compare) fn as_read(page: &'a PageShapes) -> InFile<'a> {
        InFile { page, read_as: HashMap::new() }
    }

    /// The entry `page` of a page that is compared as an earlier save had it, whose entry then was `saved`.
    pub(in crate::write::changes::compare) fn of_saved(page: &'a PageShapes, saved: &PageShapes, work: &mut WriteWork) -> InFile<'a> {
        work.order_steps = work.order_steps.saturating_add(saved.modelled() as u64);
        if saved.ordinal_map().iter().all(|(id, ordinal)| page.ordinal(*id) == Some(*ordinal)) {
            return InFile::as_read(page);
        }
        work.order_steps = work.order_steps.saturating_add(page.modelled() as u64);
        let read: HashMap<u32, u32> = page.ordinal_map().iter().map(|(id, ordinal)| (*ordinal, *id)).collect();
        let other = saved.ordinal_map().iter().map(|(id, ordinal)| (*id, read.get(ordinal).copied()));
        InFile { page, read_as: other.filter(|(id, read)| *read != Some(*id)).collect() }
    }

    /// The entry itself, whose `ID`s are those of the read.
    pub(in crate::write::changes::compare) fn page(&self) -> &'a PageShapes {
        self.page
    }

    /// The `ID` that the read gave the shape `id`.
    pub(in crate::write::changes::compare) fn read_as(&self, id: u32) -> Option<u32> {
        self.read_as.get(&id).copied().unwrap_or(Some(id))
    }

    pub(in crate::write::changes::compare) fn has_tier2(&self, id: u32) -> bool {
        self.read_as(id).is_some_and(|id| self.page.has_tier2(id))
    }

    pub(in crate::write::changes::compare) fn stale(&self, id: u32) -> &'a [Key] {
        self.read_as(id).map_or(&[], |id| self.page.stale(id))
    }

    pub(in crate::write::changes::compare) fn natives(&self, id: u32) -> Option<Natives> {
        self.page.natives(self.read_as(id)?)
    }

    pub(in crate::write::changes::compare) fn markup_words(&self, id: u32) -> Option<&'a MarkupWords> {
        self.page.markup_words(self.read_as(id)?)
    }

    pub(in crate::write::changes::compare) fn has_top_words(&self, id: u32) -> bool {
        self.read_as(id).is_some_and(|id| self.page.has_top_words(id))
    }

    pub(in crate::write::changes::compare) fn default_margins(&self, id: u32) -> u8 {
        self.read_as(id).map_or(0, |id| self.page.default_margins(id))
    }

    pub(in crate::write::changes::compare) fn face_words(&self, id: u32) -> Option<WordsFps> {
        self.page.face_words(self.read_as(id)?)
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/changes/compare/document/in_file/tests.rs"]
mod tests;

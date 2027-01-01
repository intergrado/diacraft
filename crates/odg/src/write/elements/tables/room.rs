//! The bytes that the copies and the markup of a save may take: the repeated rows and cells of tables that it cuts, the row styles it writes, the markup of the words of shapes and the
//! automatic styles. A file can state each at any size, and a drawing takes one for each of its places, so each is counted before it is kept, against the most one part holds and against the bytes a save may copy.

use crate::limits::Limits;
use crate::write::elements::frame::Editor;
use crate::write::splice::most_of_a_part;
use crate::write::{WriteError, WriteWork};

/// What the copies of the rows and cells are, as a refusal says it.
const ROWS_AND_CELLS: &str = "bytes in the repeated rows and cells of the tables that are written into";

/// What the copies of the row styles of tables are, as a refusal says it.
pub(super) const ROW_STYLES: &str = "bytes in the row styles that a save writes into tables";

/// What the markup of the words of shapes is, as a refusal says it.
const WORDS: &str = "bytes of the words that a save writes, with their markup";

/// What the automatic styles, their copies and what is added to them are, as a refusal says it.
const STYLES: &str = "bytes of the styles that a save writes";

/// What the copies of master pages and the new ones are, as a refusal says it.
const MASTERS: &str = "bytes of the master pages that a save writes";

/// What the copies and the markup made so far took, and the most they may.
#[derive(Clone, Copy)]
pub(crate) struct Room {
    made: u64,
    most: u64,
}

impl Room {
    pub(in crate::write) fn of(limits: &Limits) -> Room {
        Room { made: 0, most: most_of_a_part(limits) }
    }

    /// Takes `bytes` of a copy of a row or a cell, before it is made.
    pub(super) fn take(&mut self, bytes: usize, work: &mut WriteWork, limits: &Limits) -> Result<(), WriteError> {
        self.take_as(ROWS_AND_CELLS, bytes, work, limits)
    }

    /// [`Room::take`] for a copy of what `what` says, which a refusal names.
    pub(super) fn take_as(&mut self, what: &'static str, bytes: usize, work: &mut WriteWork, limits: &Limits) -> Result<(), WriteError> {
        self.count_as(what, bytes)?;
        work.charge_copy(bytes, limits)
    }

    /// Takes `bytes` of a style copied whole, before the copy is put in: counted here, and charged as a style copied ([`WriteWork::charge_style_copy`]).
    pub(in crate::write) fn take_style_copy(&mut self, bytes: usize, work: &mut WriteWork, limits: &Limits) -> Result<(), WriteError> {
        self.count_as(STYLES, bytes)?;
        work.charge_style_copy(bytes, limits)
    }

    /// [`Room::count`], refused past the most as more of what `what` says.
    fn count_as(&mut self, what: &'static str, bytes: usize) -> Result<(), WriteError> {
        if !self.count(bytes) {
            return Err(WriteError::Limit { what, max: self.most });
        }
        Ok(())
    }

    /// Counts `bytes` more. → whether all that was counted is within the most.
    fn count(&mut self, bytes: usize) -> bool {
        self.made = self.made.saturating_add(bytes as u64);
        self.made <= self.most
    }

    /// The bytes still within the most.
    fn left(&self) -> usize {
        usize::try_from(self.most.saturating_sub(self.made)).unwrap_or(usize::MAX)
    }
}

impl Editor<'_, '_> {
    /// How many bytes of markup the part still takes: a writer of markup stops once it has built more.
    pub(crate) fn markup_left(&self) -> usize {
        self.markup_room.unwrap_or_else(|| Room::of(self.limits)).left()
    }

    /// Refuses markup of `bytes` that is being built, when the part has no room for it. Counts nothing.
    pub(crate) fn markup_fits(&self, bytes: usize) -> Result<(), WriteError> {
        let room = self.markup_room.unwrap_or_else(|| Room::of(self.limits));
        if bytes > room.left() {
            return Err(WriteError::Limit { what: WORDS, max: room.most });
        }
        Ok(())
    }

    /// Counts `bytes` of the markup of words, before it is kept: what is counted is what the save puts into the part.
    pub(crate) fn count_markup(&mut self, bytes: usize) -> Result<(), WriteError> {
        let limits = self.limits;
        self.markup_room.get_or_insert_with(|| Room::of(limits)).take_as(WORDS, bytes, self.work, limits)
    }

    /// Counts `bytes` of an automatic style, or of what is added to one, before it is put into the part.
    pub(crate) fn count_style(&mut self, bytes: usize) -> Result<(), WriteError> {
        let limits = self.limits;
        self.style_bytes = self.style_bytes.saturating_add(bytes);
        self.markup_room.get_or_insert_with(|| Room::of(limits)).take_as(STYLES, bytes, self.work, limits)
    }

    /// [`Editor::count_style`] for a style copied whole.
    pub(crate) fn count_style_copy(&mut self, bytes: usize) -> Result<(), WriteError> {
        let limits = self.limits;
        self.style_bytes = self.style_bytes.saturating_add(bytes);
        self.markup_room.get_or_insert_with(|| Room::of(limits)).take_style_copy(bytes, self.work, limits)
    }

    /// Refuses a part that what the save has put into it, with `built` bytes more that are made for it, already passes ([`Splicer::within`](crate::write::splice::Splicer::within)).
    pub(crate) fn within_part(&self, built: usize) -> Result<(), WriteError> {
        self.splicer.within(built, most_of_a_part(self.limits))
    }

    /// Counts `bytes` of a master page, or of a piece of one, before it is put into the part.
    pub(crate) fn count_master(&mut self, bytes: usize) -> Result<(), WriteError> {
        let limits = self.limits;
        self.markup_room.get_or_insert_with(|| Room::of(limits)).take_as(MASTERS, bytes, self.work, limits)
    }

    /// The count as it stands, for [`Editor::take_back_markup`].
    pub(crate) fn markup_count(&self) -> (Option<Room>, usize) {
        (self.markup_room, self.style_bytes)
    }

    /// Takes the count back to what it was at `then`, for markup that was made since and is not kept. The automatic styles made since stay in the part, and stay counted.
    pub(crate) fn take_back_markup(&mut self, (room, styles): (Option<Room>, usize)) {
        let (made, limits) = (self.style_bytes.saturating_sub(styles), self.limits);
        self.markup_room = room;
        // (Within the most: these bytes were counted with more beside them.)
        let _within = self.markup_room.get_or_insert_with(|| Room::of(limits)).count(made);
    }

    /// Puts `markup` after `out`, counted first.
    pub(crate) fn push_markup(&mut self, out: &mut String, markup: &str) -> Result<(), WriteError> {
        self.count_markup(markup.len())?;
        out.push_str(markup);
        Ok(())
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/write/elements/tables/room/kani_proofs.rs"]
mod kani_proofs;

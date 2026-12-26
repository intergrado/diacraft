//! The budget of the part that is being made.

use crate::limits::Limits;
use crate::test_support::caps;
use crate::write::WriteError;

/// Why a part with more items than a read of the file takes is refused.
const TOO_MANY_ITEMS: &str =
    "more items in one page or master part than a read of the file takes (its shapes are written out one by one, shared sheets and all)";

/// Why a part with more bytes than a read of the file takes is refused.
const TOO_MANY_BYTES: &str =
    "more bytes in one page or master part than a read of the file takes (its shapes are written out one by one, shared sheets and all)";

/// Why a shape with more items than a read of the file takes is refused.
const TOO_MANY_ITEMS_OF_A_SHAPE: &str =
    "more items in one shape of a page or master part than a read of the file takes (a group is one shape, with its members)";

thread_local! {
    static ROOM: std::cell::Cell<Option<Room>> = const { std::cell::Cell::new(None) };
}

/// The room of the part that is being made, until it is dropped (and then the room of the part that was being made before it, if any: a part is made inside another's save).
pub(in crate::write) struct PartRoom {
    outer: Option<Room>,
    /// The most items and bytes of a part.
    most: Room,
}

/// What is left of what the reader takes of **one part**, as the part is made: its items and the bytes it is written as, at the caps the read-back of the save holds it to
/// (`Limits::default()`: [`diacraft_opc::xml::XmlLimits::max_nodes`] for a part that is a tree, [`Limits::max_part_items`] for a page or master part, and [`Limits::max_xml_bytes`]). A model whose
/// shapes hold equal sheets is a few megabytes held and, written out shape by shape, gigabytes of text (ten thousand shapes of a thousand rows are 100 million items): the writer counts what each
/// shape makes and stops at the shape that passes a cap, in words, and does not wait for the read-back to find a part it has no room for.
#[derive(Clone, Copy)]
pub(super) struct Room {
    items: usize,
    /// What is left of the items of the one tree in hand ([`one_tree`]). No bound when none is.
    tree: usize,
    bytes: u64,
}

impl PartRoom {
    /// Starts a part that is made as one tree and already holds `items` items and `bytes` bytes (a part that is patched holds what the file has of it).
    pub(in crate::write) fn enter(items: usize, bytes: u64) -> PartRoom {
        PartRoom::within(Limits::default().opc.xml.max_nodes, items, bytes)
    }

    /// Starts a page or master part that is written one shape at a time, as [`PartRoom::enter`] starts one that is a tree. Each shape is made in [`one_tree`].
    pub(in crate::write) fn enter_by_shape(items: usize, bytes: u64) -> PartRoom {
        PartRoom::within(Limits::default().max_part_items, items, bytes)
    }

    /// Starts a part of at most `most_items` items.
    fn within(most_items: usize, items: usize, bytes: u64) -> PartRoom {
        let most = Room { items: caps::part_items(most_items), tree: usize::MAX, bytes: Limits::default().max_xml_bytes };
        let room = Room { items: most.items.saturating_sub(items), bytes: most.bytes.saturating_sub(bytes), ..most };
        PartRoom { outer: ROOM.replace(Some(room)), most }
    }

    /// The items the part has so far.
    pub(in crate::write) fn items(&self) -> usize {
        self.most.items.saturating_sub(ROOM.get().map_or(0, |left| left.items))
    }

    /// Notes that the part is `bytes` bytes of text so far, whatever was taken for them before they were written: an error in words when a read takes no part of so many.
    pub(in crate::write) fn wrote(&self, bytes: u64) -> Result<(), WriteError> {
        let left = self.most.bytes.checked_sub(bytes).ok_or(WriteError::Limit(TOO_MANY_BYTES))?;
        ROOM.set(ROOM.get().map(|room| Room { bytes: left, ..room }));
        Ok(())
    }
}

impl Drop for PartRoom {
    fn drop(&mut self) {
        ROOM.set(self.outer.take());
    }
}

/// Takes `items` items and `bytes` bytes from the room of the part being made: an error in words when it has not so much. Nothing is counted when no part is being made.
pub(super) fn take_room(items: usize, bytes: u64) -> Result<(), WriteError> {
    let Some(room) = ROOM.get() else { return Ok(()) };
    let left = room.items.checked_sub(items).ok_or(WriteError::Limit(TOO_MANY_ITEMS))?;
    let tree = room.tree.checked_sub(items).ok_or(WriteError::Limit(TOO_MANY_ITEMS_OF_A_SHAPE))?;
    let bytes = room.bytes.checked_sub(bytes).ok_or(WriteError::Limit(TOO_MANY_BYTES))?;
    ROOM.set(Some(Room { items: left, tree, bytes }));
    Ok(())
}

/// What `make` gives, which makes one shape or one connect of a part that is written one at a time: the reader makes one tree of it, so it is held to the items of a tree as well as to the room of the
/// part. `held` are the items it has already.
pub(in crate::write) fn one_tree<T>(held: usize, make: impl FnOnce() -> Result<T, WriteError>) -> Result<T, WriteError> {
    let hold_to = |tree: usize| ROOM.set(ROOM.get().map(|room| Room { tree, ..room }));
    hold_to(caps::tree_items(Limits::default().opc.xml.max_nodes).saturating_sub(held));
    let made = make();
    hold_to(usize::MAX);
    made
}

/// The room of the part as it is now, for [`give_back_to`].
pub(super) fn room_now() -> Option<Room> {
    ROOM.get()
}

/// Gives back what was taken since the room was `before`: something was held to the room ahead of being made, and is taken once it is, at what it is.
pub(super) fn give_back_to(before: Option<Room>) {
    ROOM.set(before);
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/vsdx/src/write/trees/build/part_room/tests.rs"]
mod tests;

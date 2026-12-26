//! What the shapes of one chunk say.

use std::sync::Arc;

/// What the shapes of one chunk say.
#[derive(Debug)]
pub(super) struct Facts {
    /// The lowest and highest `ID` among the shapes of the chunk and those inside them.
    pub(super) lowest: u32,
    pub(super) highest: u32,
    /// The place in the chunk of the first of its shapes that is the one with the highest `ID`, or that holds it.
    pub(super) highest_at: usize,
    /// The highest of them that counts as the highest of its page (`counted_ids.rs`): no stray's, 0 for none.
    pub(super) counted: u32,
    /// How many shapes the chunk and the groups in it hold.
    pub(super) count: usize,
    /// A shape of the chunk itself has a `Relationships` cell or a `User.msvStructureType` row of its own.
    pub(super) ties_or_type: bool,
    /// A shape of the chunk or inside one has a `User.msvStructureType` row of its own: of a master's list, that an instance of it may inherit one.
    pub(super) typed_inside: bool,
    /// A shape of the chunk itself holds a `BeginX` of its own: it may be one-dimensional (every 1-D shape DiaCraft makes or a file holds has its ends of its own).
    pub(super) ends: bool,
    /// A shape of the chunk itself names, in a `User` row of its own, the timeline it stands on or the frame of the Gantt chart it is a part of.
    pub(super) owned: bool,
    /// The masters the shapes of the chunk itself name, each once.
    pub(super) masters: Box<[u32]>,
    /// How many levels of shapes were read, the chunk's own the first.
    pub(super) levels: usize,
    /// A group at the bound of the walks ([`MAX_SHAPE_DEPTH`](diacraft_doc::MAX_SHAPE_DEPTH)) was not looked into, here or further in: the figures are those of the depth they were read at.
    pub(super) cut: bool,
    /// A mark of each `Name` of a shape of the chunk itself, sorted, and the facts of the chunks inside them that mark a name of their own. A mark that is not there says that no
    /// shape has the name; one that is there says only that one may, and the shapes are then read.
    pub(super) names: Box<[u64]>,
    pub(super) inner: Box<[Arc<Facts>]>,
}

impl Facts {
    /// Takes in what a chunk of the shapes inside a shape of this chunk says, its names apart.
    pub(super) fn add_inside(&mut self, inside: &Facts) {
        self.lowest = self.lowest.min(inside.lowest);
        self.highest = self.highest.max(inside.highest);
        self.counted = self.counted.max(inside.counted);
        self.count = self.count.saturating_add(inside.count);
        self.typed_inside |= inside.typed_inside;
        self.levels = self.levels.max(inside.levels.saturating_add(1));
        self.cut |= inside.cut;
    }

    /// Whether a shape of the chunk, or inside one, may have the name marked `mark`.
    pub(super) fn may_name(&self, mark: u64) -> bool {
        self.names.binary_search(&mark).is_ok() || self.inner.iter().any(|facts| facts.may_name(mark))
    }

    /// Whether a shape of the chunk, or inside one, has a name at all.
    pub(super) fn names_something(&self) -> bool {
        !self.names.is_empty() || !self.inner.is_empty()
    }
}

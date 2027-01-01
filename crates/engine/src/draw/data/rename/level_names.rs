//! The names of the shapes of each level that a rename asks about: each level read once, and corrected after each rename.

mod names_of_level;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::sync::Arc;

use diacraft_doc::{Document, Owner, ShapeRef};

use self::names_of_level::NamesOfLevel;
use super::level_of;
use crate::draw::change_ids::{Move, Standing};

/// The levels by their owner and the path of the group whose members they are (empty for a page's top level).
#[derive(Default)]
pub(super) struct LevelNames {
    levels: BTreeMap<(Owner, Vec<u32>), NamesOfLevel>,
}

impl LevelNames {
    /// Whether another shape of the level of `at` holds `name` in any case, or the renames of this edit have given it to one.
    pub(super) fn is_taken(&mut self, doc: &Document, at: &ShapeRef, name: &str) -> bool {
        self.level(doc, at).is_some_and(|(level, place)| level.peer_holds(name, place) || level.gives(name))
    }

    /// Notes that `name` is given to the shape at `at`.
    pub(super) fn give(&mut self, doc: &Document, at: &ShapeRef, name: &str) {
        if let Some((level, _)) = self.level(doc, at) {
            level.give(name);
        }
    }

    /// The whole name `name` and the `ID` of the shape of its level that a formula reads by it now, as a name and an `ID` or as a master's stem and an `ID`, when the shape
    /// at `at` is about to take that whole name.
    pub(super) fn captured(&mut self, doc: &Document, at: &ShapeRef, name: &str) -> Option<(Arc<str>, u32)> {
        let (level, place) = self.level(doc, at)?;
        level.captured(name, place).map(|id| (Arc::from(name), id))
    }

    /// Reads the names of the shape at `at` of `doc` again, after a rename wrote them.
    pub(super) fn renamed(&mut self, doc: &Document, at: &ShapeRef) {
        let Some(list) = level_of(doc, at) else { return };
        if let Some((level, place)) = self.level(doc, at) {
            level.reread(doc, list, place);
        }
    }

    /// How the shape of `moved` stands among the others of its level, as a formula read it, now that it holds its new name.
    pub(super) fn standing(&mut self, doc: &Document, moved: &Move) -> Standing {
        self.level(doc, &moved.at).map_or_else(Standing::default, |(level, place)| level.standing(moved, place))
    }

    /// The level of the shape at `at` and the place of the shape in it, the level read from `doc` the first time it is asked for. `None` for a path that reaches no level.
    fn level(&mut self, doc: &Document, at: &ShapeRef) -> Option<(&mut NamesOfLevel, u32)> {
        let (place, parent) = at.path.split_last()?;
        let level = match self.levels.entry((at.owner, parent.to_vec())) {
            Entry::Occupied(held) => held.into_mut(),
            Entry::Vacant(free) => free.insert(NamesOfLevel::of(doc, level_of(doc, at)?)),
        };
        Some((level, *place))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/rename/level_names/tests.rs"]
mod tests;

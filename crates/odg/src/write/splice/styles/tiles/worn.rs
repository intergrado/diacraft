//! Which tile picture each shape of the drawing wears, while a save runs: the caller draws one picture for each pattern and pair of colors, and names for each shape the one
//! that is its own ([`WriteOptions::pattern_worn`](super::super::super::super::WriteOptions::pattern_worn)).

use std::cell::RefCell;
use std::collections::HashMap;

use super::{Tile, find};

/// The most shapes a save takes pictures for.
const MOST_WORN: usize = 1_000_000;

thread_local! {
    static WORN: RefCell<Worn> = RefCell::new(HashMap::new());
}

/// A shape that wears a fill pattern, and the picture it wears.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternWorn {
    pub page: u32,
    pub shape: u32,
    /// The name of the [`PatternTile`](super::PatternTile) that is its picture.
    pub tile: String,
    /// The pattern was edited since the file was read or saved, so the shape may wear another picture with the cells it had.
    pub edited: bool,
}

/// While it lives, the shapes that `wear` was given are the ones the writers find.
#[must_use]
pub(crate) struct Wearing {
    before: Worn,
}

/// By page and shape: the name of the tile that the shape wears, and whether its pattern was edited.
type Worn = HashMap<(u32, u32), (String, bool)>;

impl Drop for Wearing {
    fn drop(&mut self) {
        let before = std::mem::take(&mut self.before);
        WORN.with(|w| {
            if let Ok(mut w) = w.try_borrow_mut() {
                *w = before;
            }
        });
    }
}

/// Puts the pictures that `given` names in force for the save on this thread.
pub(crate) fn wear(given: &[PatternWorn]) -> Wearing {
    let now = given.iter().take(MOST_WORN).map(|w| ((w.page, w.shape), (w.tile.clone(), w.edited))).collect();
    let before = WORN.with(|w| w.try_borrow_mut().map(|mut w| std::mem::replace(&mut *w, now)).unwrap_or_default());
    Wearing { before }
}

/// The tile that the shape `shape` of the page `page` wears, while a save has it in force.
pub(crate) fn worn_by(page: u32, shape: u32) -> Option<Tile> {
    let (name, _) = WORN.with(|w| w.try_borrow().ok().and_then(|w| w.get(&(page, shape)).cloned()))?;
    find(&name)
}

/// Whether the pattern that the shape `shape` of the page `page` wears was edited since the file was read or saved ([`PatternWorn::edited`]).
pub(crate) fn is_edited(page: u32, shape: u32) -> bool {
    WORN.with(|w| w.try_borrow().is_ok_and(|w| w.get(&(page, shape)).is_some_and(|(_, edited)| *edited)))
}

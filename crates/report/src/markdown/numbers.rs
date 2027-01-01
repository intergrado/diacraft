//! The numbers of the items of numbered lists, which the shared reader leaves to its caller: it gives each item the number its list starts with.
//!
//! The reader's own counter (`craft_flow::ListCounter`) is for lists that start at 1 or more, and goes on counting where another list starts.

use craft_flow::ListInfo;

use crate::limits::MAX_LIST_LEVEL;

/// The lists open around the block being read, by level.
#[derive(Default)]
pub(super) struct Numbers {
    /// For a numbered list, the number it starts with and its next one; none for a bullet list and for a level that is skipped.
    open: Vec<Option<(u32, u32)>>,
}

impl Numbers {
    /// The level of the next item and its number, when its list is numbered.
    pub(super) fn item(&mut self, item: &ListInfo) -> (u8, Option<u32>) {
        let level = item.level.min(MAX_LIST_LEVEL);
        let above = usize::from(level);
        let held = self.open.get(above).copied().flatten().filter(|(start, _)| *start == item.start);
        let number = item.ordered.then(|| held.map_or(item.start, |(_, next)| next));
        self.open.resize(above, None);
        self.open.push(number.map(|number| (item.start, number.saturating_add(1))));
        (level, number)
    }

    /// Closes every list.
    pub(super) fn close(&mut self) {
        self.open.clear();
    }
}

//! The answer to whether the shapes selected of a page hold a table, kept while the drawing, its revision, the page and the selection stay as they were.

use std::cell::RefCell;

/// The answer to whether the shapes selected of a page hold a table, kept for its key.
#[derive(Debug, Default)]
pub(crate) struct TableLook {
    held: RefCell<Option<(Key, bool)>>,
}

/// What the answer was read for: the window's generation and the session's revision, the page of the selection and its shapes.
type Key = (u64, u64, u32, Vec<u32>);

impl TableLook {
    /// The answer kept for `generation`, `revision`, `page` and `selection`, or what `ask` says (once: it is kept).
    pub(crate) fn answer(&self, generation: u64, revision: u64, page: u32, selection: &[u32], ask: impl FnOnce() -> bool) -> bool {
        if let Ok(held) = self.held.try_borrow()
            && let Some((key, answer)) = held.as_ref()
            && key.0 == generation
            && key.1 == revision
            && key.2 == page
            && key.3 == selection
        {
            return *answer;
        }
        let answer = ask();
        if let Ok(mut held) = self.held.try_borrow_mut() {
            *held = Some(((generation, revision, page, selection.to_vec()), answer));
        }
        answer
    }
}

//! The ShapeSheet windows of a document that is not in front.

use super::{Changed, Last, SheetState, SheetTab};

/// The sheets of a document that gave way to another in the window: the tabs with their folds, selections and open edits, and what the last commit came to.
#[derive(Default)]
pub(crate) struct KeptTabs {
    tabs: Vec<SheetTab>,
    active: usize,
    last: Option<Last>,
    changed: Vec<Changed>,
    changed_at: Option<u64>,
}

impl KeptTabs {
    pub(crate) fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }
}

impl SheetState {
    /// Another document came to the front, whose sheets are `kept`: they are open now, and none has the focus. → those that were open.
    pub(crate) fn change_tabs(&mut self, kept: KeptTabs) -> KeptTabs {
        let left = KeptTabs {
            tabs: std::mem::take(&mut self.tabs),
            active: self.active,
            last: self.last.take(),
            changed: std::mem::take(&mut self.changed),
            changed_at: self.changed_at,
        };
        // Where they were drawn, their menu and their card go with the sheets that were open.
        self.forget_drawing();
        (self.tabs, self.active, self.last, self.changed, self.changed_at) = (kept.tabs, kept.active, kept.last, kept.changed, kept.changed_at);
        left
    }
}

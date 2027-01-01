//! Pictures that show the members of one group alone: those of a window of that group (`window/drawing_views/group_view.rs`).

use super::Pictures;

impl Pictures {
    /// The pictures show the members of the group `group` alone from now on, or whole pages for `None`. Nothing happens when they do so already. Else what was drawn is let go, for it shows
    /// something else.
    pub(crate) fn show_group(&mut self, group: Option<u32>) {
        if self.group == group {
            return;
        }
        self.group = group;
        self.image = None;
        self.apart = super::apart::Slots::default();
        self.pending.clear();
        self.skipped = None;
        self.lost = None;
        if let Some(worker) = &mut self.worker {
            worker.show_group(group);
        }
    }
}

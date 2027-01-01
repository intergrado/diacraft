//! What a view is scrolled over: the page, or in the window of a group the box round its members.

use crate::app::DiacraftApp;
use crate::edit::geom::P;

/// The box that the bars, the keys and a drag at an edge scroll a view over, in paper inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Content {
    /// Its lower left corner: that of the page is at (0, 0).
    pub(super) corner: P,
    pub(super) size: (f64, f64),
}

impl DiacraftApp {
    /// What the window scrolls over for page `page`, whose size is `size`: the page, or in the window of a group the box it was fitted to last.
    pub(crate) fn scroll_content(&self, page: u32, size: (f64, f64)) -> Content {
        let group = self.ui.drawing_views.shown_group().filter(|group| group.page() == page);
        group.map_or(Content { corner: (0.0, 0.0), size }, |group| Content { corner: group.corner(), size: group.size() })
    }
}

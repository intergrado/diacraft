//! The marks that the window lays over the page's picture. They are no part of a print, an export or a save.

use egui::Painter;

use crate::app::DiacraftApp;
use crate::edit::Cx;
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// Paints, from the back to the front: the comments' markers, the sub-process pages', the changes that Compare Drawings found while its pane is open, and what the simulation view shows.
    pub(super) fn paint_window_marks(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        self.paint_comment_markers(painter, t, cx);
        self.paint_subprocess_markers(painter, t, cx);
        self.paint_compare_marks(painter, t, cx);
        self.paint_simulation_marks(painter, t, cx);
        self.paint_simulation_counters(painter, t, cx);
    }
}

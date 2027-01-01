//! What of the panes is the person's and not a drawing's: it goes to the drawing that comes to the front.

use super::PanesState;

impl PanesState {
    /// Gives the panes of the drawing that comes to the front, `to`, what is the person's: which panes are open and where, what the docks drew of them, and what was said of the last that opened. What a pane shows
    /// or has read, and a value that was refused, are the drawing's.
    pub(crate) fn hand_over(&mut self, to: &mut PanesState) {
        to.spaces = std::mem::take(&mut self.spaces);
        to.docks = std::mem::take(&mut self.docks);
        to.floats = std::mem::take(&mut self.floats);
        to.buttons = std::mem::take(&mut self.buttons);
        to.drawn_docked = std::mem::take(&mut self.drawn_docked);
        to.focus_menu = std::mem::take(&mut self.focus_menu);
        to.news = std::mem::take(&mut self.news);
        // The maker of Pan & Zoom's picture draws in the faces the window was given.
        to.pan_zoom.picture = std::mem::take(&mut self.pan_zoom.picture);
    }
}

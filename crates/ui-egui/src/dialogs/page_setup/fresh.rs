//! The Page Setup dialog for a page not made yet (Background Page..., a page tab's Insert): what it holds besides the draft, and how the page OK made is
//! shown. Its "Open page in new window" box opens a window of the drawing (View > New Window) for the new page; the window it was made from stays on its own.

use serde_json::{Value, json};

use super::{Dialog, NewPage};
use crate::app::DiacraftApp;

/// What a dialog for a page not made yet holds besides the draft.
#[derive(Clone, Debug)]
pub(super) struct Fresh {
    /// The kind of page asked for: it decides the name the dialog offers when it opens (`Background-N` or `Page-N`) and which Type the draft starts with. The name is
    /// not changed when the Type is switched.
    pub(super) asked: NewPage,
    /// A page tab's **Insert**: OK makes the page in a step called "Insert Page", right after the tab's page when both are not background pages.
    pub(super) tab_insert: bool,
    /// The "Open page in new window" box.
    pub(super) new_window: bool,
    /// Why no window can be opened now, read before each frame of the dialog.
    pub(super) no_window: Option<String>,
}

impl DiacraftApp {
    /// Reads whether New Window can run, for the box of a dialog for a page not made yet.
    pub(super) fn read_page_setup_window(&self, dialog: &mut Dialog) {
        if let Some(fresh) = dialog.fresh.as_mut() {
            fresh.no_window = self.view_command_enabled("window.newView").err();
        }
    }

    /// Shows the page OK made, whose answer is `made`, so that what is drawn next is drawn on it; with `new_window`, in a window of its own.
    pub(super) fn show_made_page(&mut self, made: &Value, new_window: bool) {
        if new_window && let Err(why) = self.execute("window.newView", &json!({})) {
            self.say_failure(&why);
        }
        if let Some(id) = made.get("id")
            && let Err(why) = self.show_page_of_step(id)
        {
            self.say_failure(&why);
        }
    }
}

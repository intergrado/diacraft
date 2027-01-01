//! The Quick Access Toolbar: the buttons a person keeps on it, and what the window holds of it.

mod bar;
mod entry;
mod keys;
mod listed;
mod menu;
mod prefs;
mod row;
mod rows;

use std::sync::Arc;

use egui::{Pos2, Rect};

pub(crate) use entry::{Entry, entry_for, entry_of, refusal};
pub(crate) use prefs::{MOST_BUTTONS, QuickAccessPrefs};

use crate::app::DiacraftApp;
use crate::ribbon::controls;

/// What the window holds of the toolbar.
#[derive(Default)]
pub(crate) struct QuickAccess {
    /// The toolbar of a window without settings.
    own: QuickAccessPrefs,
    /// The ids `entries` was made from.
    made: Vec<String>,
    /// The buttons of the list, made again when the list changes.
    entries: Arc<[Entry]>,
    /// Where this frame drew the buttons that run a control, and More Controls: a press there is no press away from an open text.
    covered: Vec<Rect>,
    /// Where this frame drew the toolbar, the whole row below the ribbon; none while it is hidden.
    area: Option<Rect>,
    /// Where the arrow stood when its menu opened, so that a tick that moves the arrow leaves the menu where it is.
    arrow_at: Option<Rect>,
    /// The menu a right click opened, while it is open.
    menu: Option<menu::MenuOn>,
}

impl QuickAccess {
    /// Whether a press at `at` is on a button that runs a control of the ribbon.
    pub(crate) fn covers(&self, at: Pos2) -> bool {
        self.covered.iter().any(|rect| rect.contains(at))
    }
}

impl DiacraftApp {
    /// The toolbar as the person has made it: the settings', or the window's own when it has none.
    pub(crate) fn quick_access_prefs(&self) -> &QuickAccessPrefs {
        self.prefs().map_or(&self.ui.quick_access.own, |profile| &profile.get().interface.quick_access)
    }

    /// Changes the toolbar: one of the person's settings, saved as the others are, and nothing of the drawing.
    pub(crate) fn change_quick_access(&mut self, change: impl FnOnce(&mut QuickAccessPrefs)) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| change(&mut prefs.interface.quick_access));
            }
            None => change(&mut self.ui.quick_access.own),
        }
    }

    /// Whether the toolbar is shown and holds Undo, on whose button the list of steps to take back hangs.
    pub(crate) fn undo_button_shown(&self) -> bool {
        let prefs = self.quick_access_prefs();
        !prefs.hidden && prefs.buttons.iter().any(|button| button == "edit.undo")
    }

    /// The buttons made for the last frame, in their order.
    pub(crate) fn quick_access_made(&self) -> &[Entry] {
        &self.ui.quick_access.entries
    }

    /// Whether the button can be pressed now.
    pub(crate) fn quick_access_enabled(&self, entry: &Entry) -> bool {
        let ctl = controls::own_part(self, &entry.ctl);
        // The button beside Undo repeats while there is nothing to redo.
        if entry.id == "edit.redo" && !controls::ctl_enabled(self, &ctl) {
            return self.command_enabled("edit.repeat").is_ok();
        }
        controls::ctl_enabled(self, &ctl) && (entry.id != "file.save" || self.can_save())
    }

    /// The buttons of the list, in its order. An id the window does not know has none.
    pub(crate) fn quick_access_entries(&mut self) -> Arc<[Entry]> {
        let buttons = &self.quick_access_prefs().buttons;
        if *buttons != self.ui.quick_access.made {
            let made = buttons.clone();
            self.ui.quick_access.entries = made.iter().filter_map(|id| entry_of(id)).take(MOST_BUTTONS).collect();
            self.ui.quick_access.made = made;
        }
        self.ui.quick_access.entries.clone()
    }
}

/// The element's name of a button: the three first buttons keep the words they had, another has its id.
pub(crate) fn element_of(id: &str) -> String {
    match id {
        "file.save" => "qat.Save".to_owned(),
        "edit.undo" => "qat.Undo".to_owned(),
        "edit.redo" => "qat.Redo".to_owned(),
        _ => format!("qat.{id}"),
    }
}

//! `[interface.quick_access]`: the toolbar as a person has made it.

use std::collections::HashSet;

use diacraft_i18n::{filled, tn};
use serde::{Deserialize, Serialize};

use super::entry_of;

/// The most buttons the toolbar holds.
pub(crate) const MOST_BUTTONS: usize = 64;

/// The ids of the buttons of a new window.
const FIRST_BUTTONS: [&str; 3] = ["file.save", "edit.undo", "edit.redo"];

/// `[interface.quick_access]`: the buttons in their order, whether the toolbar stands below the ribbon and whether it is hidden.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct QuickAccessPrefs {
    pub buttons: Vec<String>,
    pub below: bool,
    pub hidden: bool,
}

impl QuickAccessPrefs {
    /// Leaves out what the window does not know, a second of a kind and whatever is past the [`MOST_BUTTONS`]th. → one note that says it, or none when nothing was
    /// left out.
    pub(crate) fn bring_into_range(&mut self) -> Vec<String> {
        let mut seen = HashSet::new();
        let mut kept = Vec::new();
        let mut left_out = 0_usize;
        for id in std::mem::take(&mut self.buttons) {
            if kept.len() < MOST_BUTTONS && entry_of(&id).is_some() && seen.insert(id.clone()) {
                kept.push(id);
            } else {
                left_out += 1;
            }
        }
        self.buttons = kept;
        match left_out {
            0 => Vec::new(),
            n => {
                // i18n: A note about the settings, after they are read. {n}: how many buttons were left out; {most}: the most the toolbar holds.
                let note = tn!(
                    u64::try_from(n).unwrap_or(u64::MAX),
                    "The Quick Access Toolbar left out {n} button of the settings: unknown, listed twice or past the first {most}.",
                    "The Quick Access Toolbar left out {n} buttons of the settings: unknown, listed twice or past the first {most}."
                );
                vec![filled(&note, &[("most", &MOST_BUTTONS.to_string())])]
            }
        }
    }
}

impl Default for QuickAccessPrefs {
    fn default() -> QuickAccessPrefs {
        QuickAccessPrefs { buttons: FIRST_BUTTONS.iter().map(|id| (*id).to_owned()).collect(), below: false, hidden: false }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/window/title_bar/quick_access/prefs/tests.rs"]
mod tests;

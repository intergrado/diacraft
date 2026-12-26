//! The keys of the Quick Access Toolbar's buttons: numbered from the left, 1 to 9, then 01 to 09, then 0A to 0Z.

use super::{Action, Spot, Target, Tip};
use crate::app::DiacraftApp;
use crate::window::title_bar::element_of;

/// The keys, in the order of the places. No key is another, and none is the start of another.
const KEYS: [&str; 44] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "01", "02", "03", "04", "05", "06", "07", "08", "09", "0A", "0B", "0C", "0D", "0E", "0F", "0G",
    "0H", "0I", "0J", "0K", "0L", "0M", "0N", "0O", "0P", "0Q", "0R", "0S", "0T", "0U", "0V", "0W", "0X", "0Y", "0Z",
];

impl DiacraftApp {
    /// The boxes of the toolbar's buttons, those in More Controls too: a box is drawn only over a button that is drawn. A hidden toolbar has none.
    pub(super) fn toolbar_tips(&self) -> Vec<Tip> {
        if self.quick_access_prefs().hidden {
            return Vec::new();
        }
        let tips = self.quick_access_made().iter().enumerate().filter_map(|(place, entry)| {
            let target = if entry.id == "edit.undo" { Target::UndoList } else { Target::Toolbar(place) };
            let element = element_of(entry.id);
            key_at(place).map(|key| Tip {
                key,
                enabled: self.quick_access_enabled(entry),
                action: Action::Press(target),
                element,
                spot: Spot::Button,
            })
        });
        tips.collect()
    }
}

/// The key of the button at `place` (0 is the first), or `None` past the last key.
fn key_at(place: usize) -> Option<&'static str> {
    KEYS.get(place).copied()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/ribbon/keytips/toolbar/tests.rs"]
mod tests;

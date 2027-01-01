//! OK and Cancel: the two buttons at the foot of an export's card, of a web page or of a process model. Each card draws its help button before them, in the same row.

use diacraft_i18n::{n_, text};
use egui::{RichText, vec2};

use crate::files::pages_choice::Seen;
use crate::window::theme::{self, size};

/// Draws the two buttons for the card whose controls' names start with `prefix`: whether OK or Cancel was pressed.
pub(crate) fn ok_cancel(ui: &mut egui::Ui, prefix: &str, seen: &mut Seen) -> (bool, bool) {
    let (mut ok, mut cancel) = (false, false);
    for (caption, key, pressed) in [(n_!("OK"), "ok", &mut ok), (n_!("Cancel"), "cancel", &mut cancel)] {
        let button = ui.add(egui::Button::new(RichText::new(text(caption)).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
        seen.push((format!("{prefix}.{key}"), button.rect, true));
        *pressed |= button.clicked();
    }
    (ok, cancel)
}

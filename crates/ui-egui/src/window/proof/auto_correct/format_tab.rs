//! The AutoFormat As You Type tab: the boxes of the rules that shape what is typed.

use egui::Ui;

use super::window::{Seen, words};
use super::{AutoCorrectDialog, BOXES, FIRST_TAB_BOXES};
use crate::window::theme::Tokens;

pub(super) fn show(ui: &mut Ui, t: &Tokens, dialog: &mut AutoCorrectDialog, seen: &mut Seen) {
    for (n, (key, text)) in BOXES.iter().enumerate().skip(FIRST_TAB_BOXES) {
        check_box(ui, t, dialog, n, key, text, seen);
    }
}

/// The box of switch `n`, whose key is `key`.
pub(super) fn check_box(ui: &mut Ui, t: &Tokens, dialog: &mut AutoCorrectDialog, n: usize, key: &str, text: &str, seen: &mut Seen) {
    let Some(ticked) = dialog.now.get_mut(n) else { return };
    let response = ui.checkbox(ticked, words(diacraft_i18n::text(text), t));
    seen.push((format!("autocorrect.box.{key}"), response.rect, true));
}

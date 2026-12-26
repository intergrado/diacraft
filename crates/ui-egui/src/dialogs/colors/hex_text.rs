//! The text of the Colors dialog's Hex box.

use diacraft_engine::formatting::Rgb;
use diacraft_i18n::tl;

use super::{ColorsDialog, set_new};

/// Takes the colour the Hex box holds, when the box loses the keyboard and at OK. What is no colour is told in words, and the answer is no.
pub(super) fn take(dialog: &mut ColorsDialog) -> bool {
    let text = dialog.hex.trim();
    if text == dialog.new.hex() {
        return true;
    }
    let Some(rgb) = Rgb::parse(text) else {
        // i18n: #RRGGBB and the colour #3C78D8 are what the box reads: keep them.
        dialog.error = Some(tl!("That is not a color. Write it as #RRGGBB, three pairs of hexadecimal digits (like #3C78D8).").to_owned());
        return false;
    };
    set_new(dialog, rgb);
    true
}

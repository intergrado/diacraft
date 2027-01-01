//! The nine colours of a set of theme colors, as the dialog holds them: the theme slot, the word of the command and the caption of each.

use diacraft_engine::formatting::Rgb;
use diacraft_engine::theme::ThemeSlot;
use diacraft_i18n::{context_text, filled, nc_};

/// The nine colours in the dialog's order: the accents, Dark, Light and Background.
pub(super) const SLOTS: [Slot; 9] = [
    Slot { slot: ThemeSlot::Accent(1), word: "accent1", label: nc_!("dialog.theme", "Accent {number}"), otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Accent(2), word: "accent2", label: nc_!("dialog.theme", "Accent {number}"), otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Accent(3), word: "accent3", label: nc_!("dialog.theme", "Accent {number}"), otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Accent(4), word: "accent4", label: nc_!("dialog.theme", "Accent {number}"), otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Accent(5), word: "accent5", label: nc_!("dialog.theme", "Accent {number}"), otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Accent(6), word: "accent6", label: nc_!("dialog.theme", "Accent {number}"), otherwise: Rgb(0x80, 0x80, 0x80) },
    Slot { slot: ThemeSlot::Dark, word: "dark", label: nc_!("dialog.theme", "Dark"), otherwise: Rgb(0x00, 0x00, 0x00) },
    Slot { slot: ThemeSlot::Light, word: "light", label: nc_!("dialog.theme", "Light"), otherwise: Rgb(0xFF, 0xFF, 0xFF) },
    Slot { slot: ThemeSlot::Background, word: "background", label: nc_!("dialog.theme", "Background"), otherwise: Rgb(0xFF, 0xFF, 0xFF) },
];

/// The place of Dark among [`SLOTS`].
pub(super) const DARK: usize = 6;
/// The place of Light among [`SLOTS`].
pub(super) const LIGHT: usize = 7;
/// The place of Background among [`SLOTS`].
pub(super) const BACKGROUND: usize = 8;

/// A colour of a set, as the dialog holds it: the theme slot it starts from, the word `theme.colors_new` takes it by and its caption.
pub(super) struct Slot {
    pub(super) slot: ThemeSlot,
    pub(super) word: &'static str,
    pub(super) label: &'static str,
    /// The colour used where the page's theme cannot say.
    pub(super) otherwise: Rgb,
}

impl Slot {
    /// What the dialog calls the colour, in the window's language.
    pub(super) fn caption(&self) -> String {
        let words = context_text("dialog.theme", self.label);
        match self.slot {
            ThemeSlot::Accent(number) => filled(words, &[("number", &number.to_string())]),
            _ => words.to_owned(),
        }
    }
}

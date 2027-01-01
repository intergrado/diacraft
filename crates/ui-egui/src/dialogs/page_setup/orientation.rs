//! The two radio buttons of a way the page or the paper is held.

use diacraft_engine::draw::paper::Orientation;
use diacraft_i18n::tl;
use egui::{RichText, Ui};

use crate::window::theme::{self, Tokens, size};

/// The two radio buttons of a way the page or the paper is held, greyed unless `enabled`.
pub(super) fn orientation_choice(
    ui: &mut Ui,
    t: &Tokens,
    way: &mut Orientation,
    prefix: &str,
    enabled: bool,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        for (choice, words) in [(Orientation::Portrait, tl!("Portrait")), (Orientation::Landscape, tl!("Landscape"))] {
            let colour = if enabled { t.text } else { t.text_disabled };
            let r =
                ui.add_enabled(enabled, egui::RadioButton::new(*way == choice, RichText::new(words).font(theme::font(size::LABEL)).color(colour)));
            seen.push((format!("{prefix}.{}", choice.name()), r.rect, enabled));
            if r.clicked() && *way != choice {
                *way = choice;
                changed = true;
            }
        }
    });
    changed
}

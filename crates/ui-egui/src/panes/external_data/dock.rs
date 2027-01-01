//! The heights of a dock above or below the drawing, which are those of the External Data window, and an upright title cut to its room. The person drags the edge at the drawing to
//! make the dock taller or shorter.

use egui::Ui;

use super::{HEADINGS_H, LINE_H, tabs};
use crate::window::theme::{self, Tokens, size};

/// How many lines of the list the window shows when it opens, and the fewest it is dragged to.
const OPEN_LINES: f32 = 8.0;
const LEAST_LINES: f32 = 3.0;

/// The heights of a dock above or below the drawing in a middle band `band` points tall: the one it opens at (eight lines), the least (three lines) and the most (half the
/// band, and never less than the least). The headings are over the lines and the tabs under them.
pub(in crate::panes) fn below_sizes(band: f32) -> (f32, f32, f32) {
    let band = if band.is_finite() { band.max(0.0) } else { 0.0 };
    let around = HEADINGS_H + tabs::TABS_H;
    let least = around + LEAST_LINES * LINE_H;
    let most = (band * 0.5).max(least);
    ((around + OPEN_LINES * LINE_H).min(most), least, most)
}

/// The title `title` of a pane with an upright header laid out in one line no longer than `room` points: whole when it fits, else the most of its first letters that do with an
/// ellipsis after them, and nothing when not even one does.
pub(crate) fn title_fitting(ui: &Ui, t: &Tokens, title: &str, room: f32) -> std::sync::Arc<egui::Galley> {
    let laid = |text: String| ui.painter().layout_no_wrap(text, theme::font(size::LABEL), t.text);
    let whole = laid(title.to_owned());
    if whole.size().x <= room {
        return whole;
    }
    let letters: Vec<char> = title.chars().collect();
    for take in (1..letters.len()).rev() {
        let shortened: String = letters[..take].iter().collect::<String>().trim_end().to_owned() + "\u{2026}";
        let galley = laid(shortened);
        if galley.size().x <= room {
            return galley;
        }
    }
    laid(String::new())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/external_data/dock/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/external_data/dock/kani_proofs.rs"]
mod kani_proofs;

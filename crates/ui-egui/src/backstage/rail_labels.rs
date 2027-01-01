//! The labels of the File view's column and the width they give it: as wide as the widest label needs, with a margin at each side, never narrower than [`NARROWEST`] and never wider than
//! [`WIDEST`], where a label still too wide goes on two lines. The width is measured once for a display language and the fonts in use, not in every frame. **The labels are laid out in every
//! frame**: a laid out text points at its letters in egui's picture of the letters, which egui makes anew in more cases than a key here could name (another theme, a full picture), and egui keeps
//! the layouts itself for as long as they hold.

use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{Align, FontId, Galley, Rect, Ui, pos2, vec2};

use crate::app::DiacraftApp;
use crate::commands::label::command_label;
use crate::window::theme::{self, size};

/// The narrowest and the widest the column is, in points.
pub(crate) const NARROWEST: f32 = 92.0;
pub(crate) const WIDEST: f32 = NARROWEST * 1.6;

/// The room a label keeps at each side of the column, in points.
const MARGIN: f32 = 10.0;

/// The height of an entry from which it shows its icon higher and its label lower, and the icon's side.
const TALL: f32 = 62.0;
const ICON: f32 = 26.0;

/// What the column was measured for: the display language, the fonts they are measured with (`HanFaces::measuring_with`) and the pixels to a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Measured {
    language: &'static str,
    fonts: (u32, bool),
    scale: u32,
}

/// The column's width, and what it was measured for.
#[derive(Debug, Default)]
pub(crate) struct RailLabels {
    measured: Option<Measured>,
    width: f32,
}

impl RailLabels {
    /// The words `shown` of an entry laid out in the column, for the frame that paints them.
    pub(crate) fn galley(&self, ui: &Ui, shown: &str) -> Arc<Galley> {
        let mut job = LayoutJob::simple_singleline(shown.to_owned(), label_font(), theme::UNPAINTED);
        job.halign = Align::Center;
        job.wrap = TextWrapping { max_width: self.width - 2.0 * MARGIN, max_rows: 2, ..TextWrapping::default() };
        job.break_on_newline = false;
        ui.fonts_mut(|f| f.layout_job(job))
    }
}

impl DiacraftApp {
    /// The width of the File view's column in the display language, measuring `labels` again when the language or the fonts have changed.
    pub(super) fn measure_rail(&mut self, ui: &Ui, labels: impl Iterator<Item = &'static str>) -> f32 {
        let ctx = ui.ctx();
        let measured = Measured {
            language: self.display_language_code(),
            fonts: self.ui.language.han.measuring_with(ctx),
            scale: ctx.pixels_per_point().to_bits(),
        };
        if self.ui.rail_labels.measured != Some(measured) {
            let widest = labels
                .map(|label| ui.fonts_mut(|f| f.layout_no_wrap(command_label(label).to_owned(), label_font(), theme::UNPAINTED)).size().x)
                .fold(0.0_f32, f32::max);
            self.ui.rail_labels = RailLabels { measured: Some(measured), width: column_width(widest) };
        }
        self.ui.rail_labels.width
    }
}

/// The font of a label.
fn label_font() -> FontId {
    theme::font(size::LABEL + 0.5)
}

/// The width of a column whose widest label is `widest` points wide.
pub(crate) fn column_width(widest: f32) -> f32 {
    (widest + 2.0 * MARGIN).clamp(NARROWEST, WIDEST)
}

/// Where an entry that takes `entry` puts its icon and the top of its label, which is `label` high and `rows` rows. → the icon's place and the label's top.
pub(crate) fn places_of_entry(entry: Rect, label: f32, rows: usize) -> (Rect, f32) {
    let (icon_y, label_y) =
        if entry.height() < TALL { (entry.center().y - 7.0, entry.center().y + 15.0) } else { (entry.top() + 24.0, entry.top() + 50.0) };
    let mut icon_y = icon_y;
    let mut side = ICON;
    let mut top = label_y - label / 2.0;
    if rows > 1 {
        // Two lines end at the entry's foot, and the icon takes what is left above them.
        top = top.min(entry.bottom() - label - 2.0);
        let room = (top - 1.0 - entry.top() - 2.0).max(0.0);
        side = room.min(ICON);
        icon_y = entry.top() + 2.0 + room / 2.0;
    }
    (Rect::from_center_size(pos2(entry.center().x, icon_y), vec2(side, side)), top)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/backstage/rail_labels/tests.rs"]
mod tests;

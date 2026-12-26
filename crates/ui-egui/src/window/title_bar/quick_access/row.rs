//! The row the Quick Access Toolbar stands in below the ribbon.

use egui::{Frame, Stroke, Ui, vec2};

use crate::app::DiacraftApp;
use crate::window::theme::Tokens;

/// The row is this high, in points; the drawing area and the panes give it up.
const ROW_HEIGHT: f32 = 32.0;
/// The room at the row's two ends, in points.
const ROW_PADDING: f32 = 4.0;

impl DiacraftApp {
    /// Draws the row under the ribbon, or under its tab row while the ribbon is folded, while the toolbar stands there and is shown.
    pub(crate) fn quick_access_row(&mut self, ui: &mut Ui, t: Tokens) {
        let prefs = self.quick_access_prefs();
        if !prefs.below || prefs.hidden {
            return;
        }
        let frame = Frame::new().fill(t.ribbon_fill);
        let panel = egui::Panel::top("quick_access_row").exact_size(ROW_HEIGHT).show_separator_line(false).frame(frame).show(ui, |ui| {
            let row = ui.max_rect();
            self.note("quick_access_row", row, true);
            let room = row.shrink2(vec2(ROW_PADDING, 0.0));
            self.quick_access_bar(ui, &t, room.left(), room, room.right());
            // A right click anywhere in the row is the toolbar's.
            self.ui.quick_access.area = Some(row);
        });
        let rect = panel.response.rect;
        ui.painter().hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(1.0, t.ribbon_border));
    }
}

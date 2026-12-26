//! Where the whole Shapes window stands: docked at the left of the drawing area with a divider that sizes it, or floating over the drawing
//! (and -25 to -27). Minimised, it is the strip (`strip.rs`).
//!
//! The docked pane is an egui panel, whose width egui keeps while the strip or the floating window stands in its place, so that the pane comes
//! back as wide as it was. **Floating**: a drag of the heading let go over the drawing, or Float Window, makes the pane a window of its own over
//! the drawing, as large as it was docked; the heading moves it, its edges size it, and a double-click on the heading docks it again. The floating window is the frame
//! every window that floats has (`inner_window.rs`) and is kept whole inside the program's window.

use diacraft_i18n::tl;
use egui::{Frame, Rect, Stroke, Ui, UiBuilder, pos2, vec2};

use crate::app::DiacraftApp;
use crate::stencils::metrics::{self, MIN_WIDTH, Metrics};
use crate::window::inner_window::Window;
use crate::window::theme::Tokens;
use crate::window::widgets;

impl DiacraftApp {
    /// The pane docked at the left, `left` points from the window's edge, as wide as the person made it.
    pub(super) fn shapes_docked(&mut self, ui: &mut Ui, t: &Tokens) {
        let m = metrics::at(ui.ctx().pixels_per_point());
        let screen = ui.ctx().content_rect().width();
        let panel = egui::Panel::left("shapes")
            .resizable(true)
            .default_size(m.left + m.starting_width(screen))
            .size_range((m.left + MIN_WIDTH)..=(m.left + Metrics::widest(screen)))
            .show_separator_line(false)
            .frame(Frame::new().fill(t.panel_fill))
            .show(ui, |ui| {
                let area = ui.max_rect();
                // A child lays the pane out beside the gap at the left, and the panel is told it is full, or it would shrink to nothing.
                ui.set_min_size(area.size());
                let pane = area.with_min_x((area.left() + m.left).min(area.right()));
                self.ui.panes.floats.note_docked(Window::Shapes, pane.size());
                let mut child = ui.new_child(UiBuilder::new().max_rect(pane));
                child.set_clip_rect(pane.intersect(ui.clip_rect()));
                self.pane_body(&mut child, t, &m, pane);
            });
        // i18n: The name of the handle at the right edge of the Shapes window, which makes the window wider or narrower.
        widgets::name_resize_handle(ui, "shapes", tl!("Resize the Shapes window"));
        let rect = panel.response.rect;
        ui.painter().vline(rect.right(), rect.y_range(), Stroke::new(1.0, t.separator));
        self.note("shapes.resize", Rect::from_center_size(pos2(rect.right(), rect.center().y), vec2(4.0, rect.height())), true);
    }

    /// The pane floating over the drawing, in the frame every floating window has.
    pub(super) fn shapes_floating(&mut self, ctx: &egui::Context, t: &Tokens) {
        self.float_frame(ctx, t, Window::Shapes, |app, ui, rect| {
            let m = metrics::at(ui.ctx().pixels_per_point());
            app.pane_body(ui, t, &m, rect);
        });
    }
}

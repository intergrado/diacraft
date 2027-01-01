//! The upright header of a pane that docks at the left of the drawing, above it or below it: along the pane's left edge, with its Close button and its menu at the top and its title running
//! up under them.

use egui::{Rect, Sense, Stroke, Ui, pos2, vec2};

use super::tip_when_cut;
use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::panes::external_data::dock::title_fitting;
use crate::window::inner_window::Window;
use crate::window::theme::Tokens;

/// The size of the two buttons and the step from one to the next, in points.
const BUTTON: f32 = 20.0;
const BUTTON_STEP: f32 = 22.0;

impl DiacraftApp {
    /// The header of `pane` in `strip`. `whole` is the pane's rectangle, which its title drags out of the dock.
    pub(in crate::panes) fn upright_head(&mut self, ui: &Ui, t: &Tokens, pane: Pane, strip: Rect, whole: Rect) {
        ui.painter().rect_filled(strip, 0.0, t.panel_header_fill);
        ui.painter().vline(strip.right() - 0.5, strip.y_range(), Stroke::new(1.0, t.separator));
        let close = Rect::from_center_size(pos2(strip.center().x, strip.top() + 13.0), vec2(BUTTON, BUTTON));
        let menu = close.translate(vec2(0.0, BUTTON_STEP));
        self.close_button(ui, t, pane, close);
        self.menu_button(ui, t, pane, menu);
        let room = Rect::from_min_max(pos2(strip.left(), menu.bottom() + 2.0), pos2(strip.right(), strip.bottom().max(menu.bottom() + 2.0)));
        self.upright_title(ui, t, pane, room, whole);
    }

    /// The title, turned a quarter to the left about the corner it starts at, so that it runs up the middle of `room`. A pane too low for the whole of it shows it cut short with an ellipsis.
    fn upright_title(&mut self, ui: &Ui, t: &Tokens, pane: Pane, room: Rect, whole: Rect) {
        let title = self.pane_title(pane);
        let galley = title_fitting(ui, t, &title, room.height() - 4.0);
        let shown = galley.text().to_owned();
        let text = galley.size();
        let start = pos2(room.center().x - text.y / 2.0, (room.center().y + text.x / 2.0).min(room.bottom()));
        let turned = egui::epaint::TextShape::new(start, galley, t.text).with_angle(-std::f32::consts::FRAC_PI_2);
        ui.painter().with_clip_rect(room).add(egui::Shape::Text(turned));
        // The title of the External Data window takes the keyboard when a key opened it, and is no stop of Tab at any other time: its grid and its tabs are.
        let id = ui.scope_id().with(("pane_title", pane.word()));
        let is_a_stop = pane != Pane::ExternalData || self.ui.panes.news.asks_for(pane) || ui.memory(|m| m.has_focus(id));
        let resp = ui.interact(room, id, if is_a_stop { Sense::click_and_drag() } else { Sense::CLICK | Sense::DRAG });
        self.title_heading(ui, t, pane, &resp, &title);
        self.note(self.head_part(pane, "title"), room, true);
        let resp = tip_when_cut(resp, &shown, &title);
        self.title_gesture(ui, &resp, Window::Pane(pane), whole);
        self.menu_of_title(ui, &resp, pane);
    }
}

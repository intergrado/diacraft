//! The rulers' zero moved by hand: a drag out of a ruler, or out of the corner where the rulers meet, with Ctrl (Command on a Mac) held at the
//! press, and a double-click on the corner, which puts both zeros back at the page's lower left ( `docs/commands/page.md`, "Guides in the window").
//! Each is one `page.ruler_grid` with `grid_follows`, so the grid goes with the zero on an axis
//! whose origin was not typed apart. A ruler zero is not snapped: it goes where the pointer is let go.

use diacraft_engine::snap::Axis;
use egui::{CursorIcon, Key, Painter, Response, Stroke, Ui, pos2};
use serde_json::json;

use super::guides::{paint_guide_tag, paint_tag, point_words};
use super::ruler_drag::RulerDrag;
use super::snapping::sent;
use crate::app::DiacraftApp;
use crate::edit::overlay::paint::clipped_dashes;
use crate::edit::{Cx, held_keys, inch};
use crate::window::theme::Tokens;
use crate::window::widgets::is_double_click;

/// The width of the lines that show where the zero goes, their dashes and the gaps between them, in points.
const LINE: f32 = 1.0;
const DASH: f32 = 6.0;
const GAP: f32 = 4.0;

impl DiacraftApp {
    /// The pointer on one ruler, or on the corner, for its zero: `axes` says which zeros it moves, x and y. → whether a zero is being dragged from
    /// here, so that the drag makes no guide.
    pub(super) fn zero_input(&mut self, ui: &Ui, response: &Response, cx: &Cx, axes: (bool, bool)) -> bool {
        // Ctrl is read at the press: a drag that needs movement, as the corner's does, starts later, when the key may be let go or pressed.
        if response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) {
            let held = ui.input(|i| held_keys(i).command);
            ui.ctx().data_mut(|d| d.insert_temp(response.id, held));
        }
        if axes == (true, true) && is_double_click(response) && self.ui.edit.text.is_none() {
            self.move_ruler_zero(cx.page, Some(0.0), Some(0.0));
        }
        if response.drag_started() && self.is_drawing_locked() {
            return self.says_the_drawing_is_locked();
        }
        if response.drag_started() && self.ui.edit.text.is_none() && ui.ctx().data(|d| d.get_temp::<bool>(response.id)) == Some(true) {
            self.ui.edit.gesture = None;
            self.ui.edit.ruler = Some(RulerDrag::Zero { x: axes.0, y: axes.1, page: cx.page, at: None });
        }
        let dragging = matches!(self.ui.edit.ruler, Some(RulerDrag::Zero { x, y, .. }) if (x, y) == axes);
        if dragging || (self.ui.edit.ruler.is_none() && response.hovered() && ui.input(|i| i.modifiers.command)) {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        }
        if dragging {
            self.follow_zero_drag(ui, response, cx);
        }
        dragging
    }

    /// The zero's drag as this frame has it: where it would go, and on the release the zero moved there.
    fn follow_zero_drag(&mut self, ui: &Ui, response: &Response, cx: &Cx) {
        let Some(RulerDrag::Zero { x, y, page, .. }) = self.ui.edit.ruler else { return };
        // Escape with Ctrl still held reaches no Escape handler, and a tab that a program turns leaves the drag no page to write to.
        if page != cx.page || ui.input(|i| i.key_pressed(Key::Escape)) {
            self.ui.edit.forget_ruler_drag();
            return;
        }
        let pointer = response.interact_pointer_pos().or_else(|| ui.input(|i| i.pointer.latest_pos()));
        let place = pointer.filter(|p| cx.area.contains(*p)).map(|p| cx.page_at(p));
        let at = place.map(|p| (sent(p.0), sent(p.1)));
        self.ui.edit.ruler = Some(RulerDrag::Zero { x, y, page, at });
        self.ui.edit.ruler_pointer = place;
        if response.drag_stopped() {
            self.ui.edit.forget_ruler_drag();
            if let Some(at) = at {
                self.move_ruler_zero(page, x.then_some(at.0), y.then_some(at.1));
            }
        }
    }

    /// One `page.ruler_grid` that puts the zeros given at `x` and `y`, paper inches from the page's lower left, with the grid following.
    fn move_ruler_zero(&mut self, page: u32, x: Option<f64>, y: Option<f64>) {
        let mut params = json!({"page": page, "grid_follows": true});
        if let Some(map) = params.as_object_mut() {
            for (key, value) in [("ruler_zero_x", x), ("ruler_zero_y", y)] {
                if let Some(value) = value {
                    map.insert(key.to_owned(), inch(value));
                }
            }
        }
        self.run_edit("page.ruler_grid", &params);
    }

    /// The lines that show where the zero goes while it is dragged: dashed, in the guides' colour, across the drawing area, with a tag that gives
    /// the place as the rulers read it now. Each line is an element (`canvas.zero_drag.vertical`, `canvas.zero_drag.horizontal`).
    pub(super) fn paint_ruler_zero(&mut self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Some(RulerDrag::Zero { x, y, at: Some(at), .. }) = self.ui.edit.ruler else { return };
        let stroke = Stroke::new(LINE, t.guide_line);
        for (moves, axis, value, name) in [(x, Axis::X, at.0, "canvas.zero_drag.vertical"), (y, Axis::Y, at.1, "canvas.zero_drag.horizontal")] {
            if !moves {
                continue;
            }
            let band = Self::guide_band(cx, axis, value);
            let middle = band.center();
            let ends = match axis {
                Axis::X => [pos2(middle.x, cx.area.top()), pos2(middle.x, cx.area.bottom())],
                Axis::Y => [pos2(cx.area.left(), middle.y), pos2(cx.area.right(), middle.y)],
            };
            painter.extend(clipped_dashes(cx.area, &ends, stroke, DASH, GAP));
            self.note(name, band.intersect(cx.area), false);
        }
        let Some(pointer) = self.ui.edit.ruler_pointer else { return };
        match (x, y) {
            (true, true) => {
                let Some(words) = point_words(cx, at) else { return };
                let p = cx.screen_at(pointer);
                paint_tag(painter, t, cx, words, |size| pos2(p.x + 12.0, p.y - size.y - 10.0));
            }
            (true, false) => paint_guide_tag(painter, t, cx, Axis::X, at.0, pointer),
            _ => paint_guide_tag(painter, t, cx, Axis::Y, at.1, pointer),
        }
    }
}

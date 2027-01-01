//! The marks of a window that is not in front, over the picture in its tile: the boxes and handles of the shapes selected in it, its connection points, and what the window lays over every page.
//!
//! It shows no connection point lit, no text box and no preview of a drag: they come with the window, which a press brings to the front
//! before the press acts. What only the window in front draws, as the text block of the Text Block tool, AutoConnect's arrows, action tags
//! and the mini toolbar, stays there too.

use egui::Painter;

use super::paint::paint_points;
use super::select_look;
use crate::app::DiacraftApp;
use crate::edit::{Cx, Tool};
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// Paints the marks of the page of `cx`, of the window whose state is in the window's fields.
    pub(crate) fn paint_marks_behind(&mut self, painter: &Painter, t: &Tokens, cx: &Cx) {
        // While a master of the drawing is on view, what is selected is on the drawing's own page, and stays selected there.
        if self.session.master_windows().any(|window| window.in_front) {
            return;
        }
        self.comments_listing();
        self.read_subprocess_marks(cx.page);
        let points = self.ui.show_connection_points;
        if (!self.ui.edit.selection.is_empty() || points) && self.ensure_scene(cx.page) {
            if self.is_reading_scene() && self.read_scene_ahead(cx.page) {
                painter.ctx().request_repaint();
            }
            let selected = !self.ui.edit.selection.is_empty();
            let outlines = matches!(self.ui.edit.tool, Tool::Draw(_)) && self.ui.edit.selection.len() > 1;
            let with_handles = selected && self.ui.edit.tool != Tool::TextBlock && !outlines && !self.points_shown();
            if selected {
                self.legs_update(cx);
                self.tip_update(cx);
                self.controls_update(cx);
            }
            if let Some(scene) = &self.ui.edit.scene {
                if selected {
                    select_look::paint_selection(painter, t, cx, &self.marks_to_paint(cx, scene), with_handles);
                }
                if with_handles {
                    self.paint_side_handles(painter, t, cx);
                    self.paint_bow_handle(painter, t, cx);
                    self.paint_leg_handles(painter, t, cx);
                    self.paint_tip_handle(painter, t, cx);
                    self.paint_control_handles(painter, t, cx);
                    self.paint_pin(painter, t, cx);
                }
                if points && let Some(doc) = self.session.document() {
                    paint_points(painter, t, cx, scene, doc, None, None);
                }
            }
        }
        self.paint_window_marks(painter, t, cx);
    }
}

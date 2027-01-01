//! The pale copy of the shapes that a drag moves, and the gray lines of the connectors glued to them (`drags/look.rs`).

use egui::{Painter, Shape, Stroke};

use super::screen_path;
use crate::app::DiacraftApp;
use crate::canvas::page_drawing::PageFrame;
use crate::canvas::picture::lay;
use crate::edit::Cx;
use crate::edit::geom::P;
use crate::window::theme::{Tokens, faded, select};

/// How strong the copy is over what is under it, from 0 to 1.
const STRENGTH: f32 = 0.5;

impl DiacraftApp {
    /// Paints the gray lines of a drag whose pointer has gone `by`.
    pub(super) fn paint_gray_lines(&self, painter: &Painter, t: &Tokens, cx: &Cx, by: P) {
        for line in self.ui.edit.look.lines(by) {
            painter.add(Shape::line(screen_path(cx, &line), Stroke::new(select::BOX_LINE, t.select_box)));
        }
    }

    /// Paints the copy of the shapes that a drag has taken `by`, if it is there. The shapes that are on it have no outline ([`DragLook::pictures`](crate::edit::drags::look::DragLook::pictures)).
    pub(super) fn paint_copy(&self, painter: &Painter, t: &Tokens, cx: &Cx, by: P) {
        let Some((pictures, ways)) = self.ui.edit.look.copy() else { return };
        let Some(texture) = &pictures.pieces else { return };
        let frame = PageFrame { id: cx.page, rect: cx.view.page_rect(cx.area, cx.settings.size), scale: cx.view.scale() };
        let tint = faded(t.picture_tint, STRENGTH);
        lay(painter, &frame, texture, pictures.parts.iter().zip(ways).filter_map(|(part, way)| Some((part.as_ref()?, way.gone(by), tint))));
    }
}

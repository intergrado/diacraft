//! The highlight along the side of the activity that an event being dragged would attach to, in the green of the glue marks.

use diacraft_engine::draw::attached::AttachPlace;
use egui::{Painter, Stroke};

use crate::edit::Cx;
use crate::window::theme::Tokens;

/// The width of the line along the side, and of its halo, in points.
const WIDTH: f32 = 3.0;
const HALO: f32 = 9.0;

/// Paints the side of `place`; nothing for no place.
pub(in crate::edit) fn paint_attach(painter: &Painter, t: &Tokens, cx: &Cx, place: Option<&AttachPlace>) {
    let Some(place) = place else { return };
    let [a, b] = place.ends.map(|p| cx.screen_at(p));
    if [a, b].iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
        painter.line_segment([a, b], Stroke::new(HALO, t.glue_halo));
        painter.line_segment([a, b], Stroke::new(WIDTH, t.glue_on));
    }
}

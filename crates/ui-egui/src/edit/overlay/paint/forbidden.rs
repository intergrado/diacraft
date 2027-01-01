//! The sign of a connector's end over a shape that it may not join: an outline round the shape and a barred circle at the pointer, in the colour of an error. They are two shapes, and the
//! status bar says why in words, so that nothing rests on the colour.

use std::f32::consts::FRAC_1_SQRT_2;

use egui::{Painter, Stroke, Vec2, vec2};

use super::{paint_path, preview_paths, screen_path};
use crate::edit::Cx;
use crate::edit::drags::gesture::Gesture;
use crate::edit::scene::Scene;
use crate::window::theme::Tokens;

/// The width of the sign's lines, and of the edge under the outline that parts it from the white paper in either theme, in points.
const LINE: f32 = 2.0;
const EDGE: f32 = 4.0;
/// The radius of the barred circle, and where its middle stands from the pointer, in points.
const RADIUS: f32 = 7.0;
const BESIDE: Vec2 = vec2(14.0, 14.0);

/// Paints the sign of `gesture`, where the shape under its end may not be joined.
pub(super) fn paint_sign(painter: &Painter, t: &Tokens, cx: &Cx, scene: &Scene, gesture: &Gesture) {
    let Some((shape, _)) = gesture.forbidden.refused() else { return };
    let stroke = Stroke::new(LINE, t.sheet_error);
    let paths = scene.get(shape).map(preview_paths).unwrap_or_default();
    for path in &paths {
        let points = screen_path(cx, path);
        paint_path(painter, points.clone(), Stroke::new(EDGE, t.canvas_fill));
        paint_path(painter, points, stroke);
    }
    let at = cx.screen_at(gesture.now) + BESIDE;
    painter.circle(at, RADIUS, t.canvas_fill, stroke);
    let slant = Vec2::splat(RADIUS * FRAC_1_SQRT_2);
    painter.line_segment([at - slant, at + slant], stroke);
}

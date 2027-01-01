//! The picture of a variant of a template.

use egui::{CornerRadius, Painter, Rect, Stroke, StrokeKind, pos2, vec2};

use crate::window::theme::Tokens;

/// The picture of a variant of the cross-functional flowchart: its lanes, each with its title strip, and a few steps joined across them.
pub(super) fn variant_picture(painter: &Painter, area: Rect, id: &str, t: &Tokens) {
    let ink = Stroke::new(1.0, t.text_dim);
    let vertical = id == "vertical";
    let lanes: u8 = if vertical { 4 } else { 3 };
    painter.rect(area, CornerRadius::ZERO, t.backstage_tile, ink, StrokeKind::Inside);
    for i in 0..lanes {
        let (from, to) = (f32::from(i) / f32::from(lanes), f32::from(i + 1) / f32::from(lanes));
        let lane = if vertical {
            Rect::from_min_max(pos2(area.left() + from * area.width(), area.top()), pos2(area.left() + to * area.width(), area.bottom()))
        } else {
            Rect::from_min_max(pos2(area.left(), area.top() + from * area.height()), pos2(area.right(), area.top() + to * area.height()))
        };
        painter.rect_stroke(lane, CornerRadius::ZERO, ink, StrokeKind::Inside);
        let strip = if vertical { vec2(lane.width(), 6.0) } else { vec2(8.0, lane.height()) };
        painter.rect_filled(Rect::from_min_size(lane.min, strip), CornerRadius::ZERO, t.accent);
    }
    // Each step as shares of the picture: its left, its top, its width and its height.
    let steps: &[[f32; 4]] = match id {
        "vertical" => &[[0.04, 0.2, 0.17, 0.16], [0.29, 0.42, 0.17, 0.16], [0.54, 0.62, 0.17, 0.16], [0.79, 0.8, 0.17, 0.16]],
        "shared_process" => &[[0.18, 0.08, 0.17, 0.18], [0.44, 0.1, 0.17, 0.48], [0.72, 0.74, 0.17, 0.18]],
        "horizontal" => &[[0.18, 0.08, 0.17, 0.18], [0.44, 0.41, 0.17, 0.18], [0.72, 0.74, 0.17, 0.18]],
        _ => &[[0.26, 0.08, 0.17, 0.18], [0.64, 0.41, 0.17, 0.18]],
    };
    let at = |s: &[f32; 4]| {
        let min = pos2(area.left() + s[0] * area.width(), area.top() + s[1] * area.height());
        Rect::from_min_size(min, vec2(s[2] * area.width(), s[3] * area.height()))
    };
    for pair in steps.windows(2) {
        if let [a, b] = pair {
            painter.line_segment([at(a).center(), at(b).center()], ink);
        }
    }
    for step in steps {
        painter.rect(at(step), CornerRadius::same(1), t.accent_soft, Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    // The template's own drawing has its separators.
    if !matches!(id, "horizontal" | "shared_process" | "vertical") {
        let x = area.center().x;
        painter.line_segment([pos2(x, area.top()), pos2(x, area.bottom())], ink);
    }
}

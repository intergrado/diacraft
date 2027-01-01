//! What a scroll bar looks like: its track, its arrows and its thumb, in the colours of the theme.

use egui::{CornerRadius, Painter, Pos2, Shape, Stroke, vec2};

use super::axis::Axis;
use super::bar::{Bar, Dir, Part};
use super::thumb::Thumb;
use crate::window::theme::Tokens;

/// Half the side of the triangle of an arrow, in points.
const ARROW: f32 = 3.5;

/// Paints `bar` over `axis`, its thumb `inset` points from each side. The thumb is darker (in the light theme) or lighter (in the dark one) while the pointer is over it or holds it (`hot`).
pub(super) fn paint_bar(painter: &Painter, t: &Tokens, bar: &Bar, axis: &Axis, hot: bool, inset: f32) {
    painter.rect_filled(bar.rect, 0.0, t.ruler_fill);
    let line = Stroke::new(1.0, t.separator);
    match bar.dir {
        Dir::Across => painter.hline(bar.rect.x_range(), bar.rect.top(), line),
        Dir::Down => painter.vline(bar.rect.left(), bar.rect.y_range(), line),
    };
    for (part, forward) in [(Part::Less, false), (Part::More, true)] {
        let points = arrow(bar.dir, forward, bar.part(part).center());
        painter.add(Shape::convex_polygon(points.to_vec(), t.text_dim, Stroke::NONE));
    }
    let thumb = Thumb::of(axis, bar.track_length());
    let inner = bar.thumb_face(&thumb, inset);
    if inner.is_positive() {
        let round = CornerRadius::same(3);
        painter.rect_filled(inner, round, if hot { t.text } else { t.text_dim });
    }
}

fn arrow(dir: Dir, forward: bool, at: Pos2) -> [Pos2; 3] {
    let way = if forward { 1.0 } else { -1.0 };
    let along = match dir {
        Dir::Across => vec2(way, 0.0),
        Dir::Down => vec2(0.0, way),
    };
    let across = vec2(along.y, along.x);
    let tip = at + along * ARROW;
    let back = at - along * ARROW;
    [tip, back + across * ARROW, back - across * ARROW]
}

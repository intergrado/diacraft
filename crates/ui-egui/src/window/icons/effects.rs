//! The drawings of a shape's effects: a reflection, a glow, soft edges, a bevel and a turn in space. Shadow's is in `drawings.rs`.

use std::f32::consts::PI;

use egui::{CornerRadius, Rect, Shape, Stroke};

use super::{Base, P, Pen};
use crate::window::theme;

/// Draws the effect `base` stands for.
pub(super) fn draw(pen: &Pen<'_>, base: Base) {
    match base {
        Base::Reflection => reflection(pen),
        Base::Glow => glow(pen),
        Base::SoftEdges => soft_edges(pen),
        Base::Bevel => bevel(pen),
        _ => turned_square(pen),
    }
}

/// A triangle standing on a line, and its image in the mirror under it, which fades as it goes down.
fn reflection(pen: &Pen<'_>) {
    pen.poly(&[(0.5, 0.04), (0.84, 0.48), (0.16, 0.48)], pen.fill);
    pen.line((0.04, 0.54), (0.96, 0.54));
    let (top, tip, half) = (0.6, 0.98, 0.34);
    let half_at = |y: f32| half * (tip - y) / (tip - top);
    for (from, to, strength) in [(top, 0.72, 0.8), (0.72, 0.84, 0.5), (0.84, tip, 0.25)] {
        let (upper, lower) = (half_at(from), half_at(to));
        tint(pen, &[(0.5 - upper, from), (0.5 + upper, from), (0.5 + lower, to), (0.5 - lower, to)], strength);
    }
}

/// A square with rounded corners and a halo round it.
fn glow(pen: &Pen<'_>) {
    soft_square(pen, 0.0, 0.2);
    soft_square(pen, 0.13, 0.4);
    pen.rect((0.28, 0.28), (0.72, 0.72), pen.fill);
}

/// A square with no outline, whose edge fades out in steps.
fn soft_edges(pen: &Pen<'_>) {
    for (inset, strength) in [(0.02, 0.12), (0.11, 0.2), (0.2, 0.35), (0.29, 1.0)] {
        soft_square(pen, inset, strength);
    }
}

/// A square with bevelled edges: the face in the middle, and the slopes under and right of it in shade.
fn bevel(pen: &Pen<'_>) {
    pen.rect((0.06, 0.06), (0.94, 0.94), pen.fill);
    tint(pen, &[(0.3, 0.7), (0.7, 0.7), (0.94, 0.94), (0.06, 0.94)], 0.6);
    tint(pen, &[(0.7, 0.3), (0.94, 0.06), (0.94, 0.94), (0.7, 0.7)], 0.35);
    pen.rect((0.3, 0.3), (0.7, 0.7), pen.fill);
    for (outer, inner) in [((0.06, 0.06), (0.3, 0.3)), ((0.94, 0.06), (0.7, 0.3)), ((0.94, 0.94), (0.7, 0.7)), ((0.06, 0.94), (0.3, 0.7))] {
        pen.line(outer, inner);
    }
}

/// A square turned about its upright axis, seen in perspective, and under it an arrow round the axis.
fn turned_square(pen: &Pen<'_>) {
    pen.poly(&[(0.18, 0.04), (0.82, 0.18), (0.82, 0.6), (0.18, 0.74)], pen.fill);
    let arc = pen.ellipse_pts((0.5, 0.78), 0.36, 0.15, 0.1, PI - 0.1);
    pen.acc_path(&arc);
    pen.acc_path(&[(0.1, 0.96), (0.14, 0.8), (0.3, 0.83)]);
}

/// A rounded square `inset` from the box's edges, in the accent at `strength` of its full colour.
fn soft_square(pen: &Pen<'_>, inset: f32, strength: f32) {
    let area = Rect::from_two_pos(pen.pt((inset, inset)), pen.pt((1.0 - inset, 1.0 - inset)));
    pen.p.rect_filled(area, CornerRadius::from(area.width() * 0.25), theme::faded(pen.acc, strength));
}

/// A four-cornered area with no outline, in the accent at `strength` of its full colour.
fn tint(pen: &Pen<'_>, corners: &[P], strength: f32) {
    let points = corners.iter().map(|corner| pen.pt(*corner)).collect();
    pen.p.add(Shape::convex_polygon(points, theme::faded(pen.acc, strength), Stroke::NONE));
}

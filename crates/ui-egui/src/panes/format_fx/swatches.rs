//! The painting of the gradient bar and of the pattern tiles: our own artwork (gives only the kind of each pattern).

use diacraft_engine::formatting::{GradientLook, Rgb};
use egui::{CornerRadius, Mesh, Painter, Rect, Stroke, StrokeKind, pos2, vec2};

use crate::window::theme::{self, Tokens};

/// The lines a hatch is made of.
#[derive(Clone, Copy)]
enum Lines {
    Horizontal,
    Vertical,
    Rising,
    Falling,
    Grid,
    Lattice,
}

/// Paints the gradient as it runs from the first stop to the last along the bar (a stop's transparency shows the bar's ground through it).
pub(super) fn paint_bar(painter: &Painter, rect: Rect, g: &GradientLook, t: &Tokens, enabled: bool) {
    painter.rect_filled(rect, CornerRadius::same(2), t.input_fill);
    if enabled && !g.stops.is_empty() {
        let mut mesh = Mesh::default();
        let steps = 48_usize;
        for i in 0..=steps {
            let at = i as f64 / steps as f64;
            let (r, gc, b, a) = crate::features::format_fx::gradient_colour_at(g, at);
            let x = rect.left() + rect.width() * at as f32;
            let colour = theme::document_colour_alpha(r, gc, b, a);
            mesh.colored_vertex(pos2(x, rect.top()), colour);
            mesh.colored_vertex(pos2(x, rect.bottom()), colour);
            if i > 0 {
                let k = (i * 2) as u32;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k, k + 1);
            }
        }
        painter.add(egui::Shape::mesh(mesh));
    }
    painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
}

/// Paints the swatch of the pattern `number` (2 to 24) in `rect`: the colour between the marks, then the marks (our own artwork: a
/// kind of fill and no Microsoft bitmap).
pub(super) fn paint_pattern(painter: &Painter, rect: Rect, number: u8, fore: Rgb, back: Rgb, t: &Tokens, enabled: bool) {
    let ground = if enabled { theme::document_colour(back.0, back.1, back.2) } else { t.icon_fill_disabled };
    let ink = if enabled { theme::document_colour(fore.0, fore.1, fore.2) } else { t.icon_ink_disabled };
    let clip = painter.with_clip_rect(rect);
    clip.rect_filled(rect, CornerRadius::ZERO, ground);
    // (what it draws, the step between marks in points, the weight of a mark in points)
    let hatch = |kind: Lines, step: f32, weight: f32| paint_lines(&clip, rect, kind, step, weight, ink);
    match number {
        2 => hatch(Lines::Rising, 6.0, 1.0),
        3 => hatch(Lines::Grid, 6.0, 1.0),
        4 => hatch(Lines::Lattice, 6.0, 1.0),
        5 => hatch(Lines::Falling, 6.0, 1.0),
        6 => hatch(Lines::Horizontal, 5.0, 1.0),
        7 => hatch(Lines::Vertical, 5.0, 1.0),
        8..=12 => {
            // Speckle: the lower the number the fewer the dots (8 is the densest).
            let keep = [8, 6, 4, 2, 1][usize::from(number - 8)];
            let mut n = 0_u32;
            let mut y = rect.top() + 1.0;
            while y < rect.bottom() {
                let mut x = rect.left() + 1.0;
                while x < rect.right() {
                    n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                    if (n >> 16) % 10 < keep {
                        clip.rect_filled(Rect::from_min_size(pos2(x, y), vec2(1.5, 1.5)), CornerRadius::ZERO, ink);
                    }
                    x += 2.5;
                }
                y += 2.5;
            }
        }
        13 => hatch(Lines::Horizontal, 5.0, 3.0),
        14 => hatch(Lines::Vertical, 5.0, 3.0),
        15 => hatch(Lines::Falling, 5.0, 3.0),
        16 => hatch(Lines::Rising, 5.0, 3.0),
        17 => {
            let cell = 4.0;
            let mut row = 0;
            let mut y = rect.top();
            while y < rect.bottom() {
                let mut x = rect.left() + if row % 2 == 0 { 0.0 } else { cell };
                while x < rect.right() {
                    clip.rect_filled(Rect::from_min_size(pos2(x, y), vec2(cell, cell)), CornerRadius::ZERO, ink);
                    x += cell * 2.0;
                }
                y += cell;
                row += 1;
            }
        }
        18 => hatch(Lines::Grid, 3.0, 1.0),
        19 => hatch(Lines::Horizontal, 3.0, 1.0),
        20 => hatch(Lines::Vertical, 3.0, 1.0),
        21 => hatch(Lines::Falling, 3.0, 1.0),
        22 => hatch(Lines::Rising, 3.0, 1.0),
        23 => hatch(Lines::Grid, 3.0, 0.5),
        _ => hatch(Lines::Lattice, 3.0, 0.5),
    }
}

/// Lines in `rect` every `step` points, `weight` points thick.
fn paint_lines(painter: &Painter, rect: Rect, kind: Lines, step: f32, weight: f32, ink: egui::Color32) {
    let stroke = Stroke::new(weight, ink);
    let (w, h) = (rect.width(), rect.height());
    let across = |painter: &Painter, rising: bool| {
        // Diagonals at 45 degrees: a line for each step along the longer side, beyond the corners.
        let mut d = -h;
        while d < w {
            let (a, b) = if rising {
                (pos2(rect.left() + d, rect.bottom()), pos2(rect.left() + d + h, rect.top()))
            } else {
                (pos2(rect.left() + d, rect.top()), pos2(rect.left() + d + h, rect.bottom()))
            };
            painter.line_segment([a, b], stroke);
            d += step;
        }
    };
    let (rows, columns) = match kind {
        Lines::Horizontal | Lines::Grid => (true, matches!(kind, Lines::Grid)),
        Lines::Vertical => (false, true),
        _ => (false, false),
    };
    if rows {
        let mut y = rect.top() + step / 2.0;
        while y < rect.bottom() {
            painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], stroke);
            y += step;
        }
    }
    if columns {
        let mut x = rect.left() + step / 2.0;
        while x < rect.right() {
            painter.line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], stroke);
            x += step;
        }
    }
    match kind {
        Lines::Rising => across(painter, true),
        Lines::Falling => across(painter, false),
        Lines::Lattice => {
            across(painter, true);
            across(painter, false);
        }
        _ => {}
    }
}

//! The signs of what a check found. The three differ in shape and in what stands in them, so that they are told apart without their colours.

use diacraft_engine::simulation::Weight;
use diacraft_i18n::tl;
use egui::epaint::PathShape;
use egui::{Align2, Color32, FontId, Painter, Pos2, Shape, Stroke, vec2};

use crate::window::theme::Tokens;

/// The side of a sign's square, at every zoom, in points.
pub(super) const SIDE: f32 = 16.0;

/// The word for a weight, which stands beside its sign.
pub(super) fn word(weight: Weight) -> &'static str {
    match weight {
        // i18n: What a check of a process found: this keeps the simulation from running.
        Weight::Stops => tl!("Stops the run"),
        // i18n: What a check of a process found: a value that the simulation needs is missing.
        Weight::Missing => tl!("Missing"),
        // i18n: What a check of a process found: the simulation runs, and this is good to know.
        Weight::Warns => tl!("Warning"),
    }
}

/// Paints the sign of `weight` round `middle`: a full circle with a bar for what stops a run, a square on its corner with a question mark for what is missing, and a triangle with an
/// exclamation mark for a warning.
pub(super) fn paint(painter: &Painter, t: &Tokens, middle: Pos2, weight: Weight) {
    let half = SIDE * 0.5;
    match weight {
        Weight::Stops => {
            painter.circle(middle, half, t.compare_removed, Stroke::new(1.0, t.panel_fill));
            painter.line_segment([middle - vec2(4.0, 0.0), middle + vec2(4.0, 0.0)], Stroke::new(2.5, t.panel_fill));
        }
        Weight::Missing => {
            let corners = [vec2(0.0, -half), vec2(half, 0.0), vec2(0.0, half), vec2(-half, 0.0)].map(|to| middle + to);
            outlined(painter, t, &corners, t.compare_changed);
            letter(painter, middle, "?", t.compare_changed);
        }
        Weight::Warns => {
            let corners = [vec2(0.0, -half), vec2(half, half - 1.0), vec2(-half, half - 1.0)].map(|to| middle + to);
            outlined(painter, t, &corners, t.accent);
            letter(painter, middle + vec2(0.0, 2.0), "!", t.accent);
        }
    }
}

fn outlined(painter: &Painter, t: &Tokens, corners: &[Pos2], ink: Color32) {
    painter.add(Shape::Path(PathShape::convex_polygon(corners.to_vec(), t.panel_fill, Stroke::new(1.5, ink))));
}

fn letter(painter: &Painter, middle: Pos2, letter: &str, ink: Color32) {
    painter.text(middle, Align2::CENTER_CENTER, letter, FontId::proportional(11.0), ink);
}

//! The ways a pattern covers, as pictures to choose from in the dialog of a pattern, each drawn by code: a small shape for a fill, a bent line for a line pattern and the end of a
//! slanted line for a line end. The words of a choice are its name and its tip, and those of the chosen one stand under the pictures.

use egui::{Color32, CornerRadius, Painter, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use super::Modes;
use crate::stencils::PatternUse;
use crate::window::theme::{self, Tokens, size};

/// The size of a tile, and the room between two.
const TILE: Vec2 = vec2(78.0, 54.0);
const GAP: f32 = 6.0;

/// The room between the edge of a tile and its picture.
const EDGE: f32 = 9.0;

/// Draws a tile for each of `modes`, the word and the words of a way that the type `kind` covers, and marks `chosen`. → the one that was pressed.
pub(super) fn mode_tiles(
    ui: &mut Ui,
    t: &Tokens,
    kind: PatternUse,
    modes: Modes,
    chosen: &str,
    seen: &mut Vec<(String, Rect, bool)>,
) -> Option<&'static str> {
    let mut pressed = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        for (mode, words) in modes {
            let (on, words) = (*mode == chosen, diacraft_i18n::text(words));
            let (rect, resp) = ui.allocate_exact_size(TILE, Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, words));
            let painter = ui.painter();
            painter.rect_filled(rect, CornerRadius::same(3), if on { t.accent_soft } else { t.input_fill });
            paint(painter, rect.shrink(EDGE), t, kind, mode);
            let ring = match (on, resp.hovered()) {
                (true, _) => Stroke::new(2.0, t.accent),
                (false, true) => Stroke::new(1.5, t.accent_hover),
                (false, false) => Stroke::new(1.0, t.input_border),
            };
            painter.rect_stroke(rect, CornerRadius::same(3), ring, StrokeKind::Inside);
            if resp.has_focus() {
                painter.rect_stroke(rect, CornerRadius::same(4), Stroke::new(2.0, t.text), StrokeKind::Outside);
            }
            seen.push((format!("pattern.mode.{mode}"), rect, true));
            if resp.on_hover_text(words).clicked() {
                pressed = Some(*mode);
            }
        }
    });
    let shown = pressed.unwrap_or(chosen);
    if let Some((_, words)) = modes.iter().find(|(mode, _)| *mode == shown) {
        ui.add_space(3.0);
        let words = RichText::new(diacraft_i18n::text(words)).font(theme::font(size::LABEL)).color(t.text);
        ui.add(egui::Label::new(words).wrap());
    }
    pressed
}

/// The picture of the way `mode` of the type `kind`, in `r`.
fn paint(painter: &Painter, r: Rect, t: &Tokens, kind: PatternUse, mode: &str) {
    match kind {
        PatternUse::Fill => fill(painter, r, t, mode),
        PatternUse::Line => line(painter, r, t, mode),
        PatternUse::End => end(painter, r, t, mode == "upright"),
    }
}

/// A shape with a diamond in it: many small ones, a small one in the middle, or one as big as the shape.
fn fill(painter: &Painter, shape: Rect, t: &Tokens, mode: &str) {
    let small = vec2(shape.width() / 5.0, shape.height() / 3.0);
    match mode {
        "centered" => diamond(painter, Rect::from_center_size(shape.center(), small), t.icon_accent),
        "stretched" => diamond(painter, shape, t.icon_accent),
        _ => {
            for row in [0.0_f32, 1.0, 2.0] {
                for column in [0.0_f32, 1.0, 2.0, 3.0, 4.0] {
                    diamond(painter, Rect::from_min_size(shape.min + vec2(column * small.x, row * small.y), small), t.icon_accent);
                }
            }
        }
    }
    painter.rect_stroke(shape, CornerRadius::ZERO, Stroke::new(1.2, t.icon_ink), StrokeKind::Middle);
}

fn diamond(painter: &Painter, r: Rect, colour: Color32) {
    let corners = vec![r.center_top(), r.right_center(), r.center_bottom(), r.left_center()];
    painter.add(egui::Shape::convex_polygon(corners, colour, Stroke::NONE));
}

/// The place `along` (0 to 1) a line that bends down and up again across `r`, and the way it runs there.
fn bend(r: Rect, along: f32) -> (Pos2, Vec2) {
    let turn = std::f32::consts::TAU * along;
    let high = r.height() * 0.3;
    let place = pos2(r.left() + r.width() * along, r.center().y + high * turn.sin());
    (place, vec2(r.width(), high * std::f32::consts::TAU * turn.cos()).normalized())
}

/// The band `half` to each side of the bent line between the places `from` and `to`, whose width at a place is `half` times what `wide` gives. Each piece of it lies over the next, so that
/// no seam shows between them.
fn band(painter: &Painter, r: Rect, (from, to): (f32, f32), half: f32, wide: impl Fn(f32) -> f32, colour: Color32) {
    const STEPS: u8 = 24;
    let side = |along: f32, sign: f32| {
        let (place, way) = bend(r, along);
        place + way.rot90() * sign * half * wide(along)
    };
    let place = |step: u8| from + (to - from) * f32::from(step) / f32::from(STEPS);
    for step in 0..STEPS {
        let (a, b) = (place(step), place(step.saturating_add(2).min(STEPS)));
        painter.add(egui::Shape::convex_polygon(vec![side(a, -1.0), side(b, -1.0), side(b, 1.0), side(a, 1.0)], colour, Stroke::NONE));
    }
}

/// A bent line made of copies: pieces that bend with it, straight pieces one after the other, one piece over its whole length, or beads on it.
fn line(painter: &Painter, r: Rect, t: &Tokens, mode: &str) {
    const PIECES: [f32; 5] = [0.0, 1.0, 2.0, 3.0, 4.0];
    let half = r.height() * 0.13;
    match mode {
        "straight" => {
            for piece in PIECES {
                let ((from, _), (to, _)) = (bend(r, piece / 5.0 + 0.01), bend(r, (piece + 1.0) / 5.0 - 0.01));
                let across = (to - from).normalized().rot90() * half;
                painter.add(egui::Shape::convex_polygon(vec![from - across, to - across, to + across, from + across], t.icon_accent, Stroke::NONE));
            }
        }
        "once" => band(painter, r, (0.0, 1.0), half * 2.2, |along| 1.0 - along, t.icon_accent),
        "on_top" => {
            let points: Vec<Pos2> = (0..=32_u8).map(|step| bend(r, f32::from(step) / 32.0).0).collect();
            painter.add(egui::Shape::line(points, Stroke::new(1.2, t.icon_ink)));
            for piece in PIECES {
                painter.circle_filled(bend(r, (piece + 0.5) / 5.0).0, half * 1.1, t.icon_accent);
            }
        }
        _ => {
            for piece in PIECES {
                band(painter, r, (piece / 5.0 + 0.02, (piece + 1.0) / 5.0 - 0.02), half, |_| 1.0, t.icon_accent);
            }
        }
    }
}

/// The end of a line that goes down to the right, with an arrow head that turns with it or stays upright.
fn end(painter: &Painter, r: Rect, t: &Tokens, upright: bool) {
    let (from, tip) = (r.left_top(), pos2(r.right() - r.width() * 0.2, r.bottom() - r.height() * 0.1));
    painter.line_segment([from, tip], Stroke::new(1.5, t.icon_ink));
    let way = if upright { vec2(1.0, 0.0) } else { (tip - from).normalized() };
    let (long, half) = (r.height() * 0.5, r.height() * 0.25);
    let back = tip - way * long;
    painter.add(egui::Shape::convex_polygon(vec![tip, back - way.rot90() * half, back + way.rot90() * half], t.icon_accent, Stroke::NONE));
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/ui-egui/src/panes/explorer/pattern_dialog/mode_tiles/kani_proofs.rs"]
mod kani_proofs;

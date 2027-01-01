//! The mark of a tag's button, the project's own and the same for every tag: an "i" in a circle.

use egui::{Painter, Rect, Stroke, pos2, vec2};

use crate::window::theme::Tokens;

/// Paints the button in `rect`, filled when `lit`: the pointer is on it, its menu is open or it has the keyboard.
pub(super) fn paint(painter: &Painter, t: &Tokens, rect: Rect, lit: bool) {
    let middle = rect.center();
    let (fill, ink) = if lit { (t.accent, t.accent_text) } else { (t.panel_fill, t.accent) };
    painter.circle(middle, 9.0, fill, Stroke::new(1.5, t.accent));
    painter.circle_filled(pos2(middle.x, middle.y - 4.5), 1.6, ink);
    painter.line_segment([middle + vec2(0.0, -1.0), middle + vec2(0.0, 5.0)], Stroke::new(2.2, ink));
}

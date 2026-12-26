//! The chevron of a control that opens a menu.

use egui::{Color32, Painter, Pos2, Stroke, pos2};

/// Paints a chevron pointing down, centred at `c`, `s` points across.
pub fn chevron(painter: &Painter, c: Pos2, s: f32, colour: Color32) {
    painter.line_segment([pos2(c.x - s, c.y - s * 0.5), pos2(c.x, c.y + s * 0.5)], Stroke::new(1.2, colour));
    painter.line_segment([pos2(c.x, c.y + s * 0.5), pos2(c.x + s, c.y - s * 0.5)], Stroke::new(1.2, colour));
}

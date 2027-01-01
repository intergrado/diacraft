//! The properties of a `style` or `linkStyle` line, for what a shape sets itself.

use super::{Dress, Tint};
use crate::limits::MAX_LINE_POINTS;

/// The properties of `style`, in the order of the table, with a comma between two. `None` when it sets none. A link gets no fill, no width and no dashes.
pub(super) fn properties(style: &Dress, is_node: bool) -> Option<String> {
    let mut all = Vec::new();
    if let Some(fill) = style.fill.filter(|_| is_node) {
        all.push(format!("fill:{}", tint(fill)));
    }
    if let Some(stroke) = style.stroke {
        all.push(format!("stroke:{}", tint(stroke)));
    }
    if let Some(width) = style.stroke_width.filter(|_| is_node).and_then(pixels) {
        all.push(format!("stroke-width:{width}px"));
    }
    if style.is_dashed && is_node {
        all.push("stroke-dasharray:5 5".to_owned());
    }
    if let Some(color) = style.color {
        all.push(format!("color:{}", hex(color)));
    }
    if style.is_bold {
        all.push("font-weight:bold".to_owned());
    }
    if style.is_italic {
        all.push("font-style:italic".to_owned());
    }
    (!all.is_empty()).then(|| all.join(","))
}

fn tint(tint: Tint) -> String {
    match tint {
        Tint::Nothing => "none".to_owned(),
        Tint::Color(color) => hex(color),
    }
}

/// `#rrggbb` in lower case, with two more digits for a color that shows through.
fn hex([red, green, blue, opacity]: [u8; 4]) -> String {
    let color = format!("#{red:02x}{green:02x}{blue:02x}");
    if opacity == u8::MAX { color } else { format!("{color}{opacity:02x}") }
}

/// A width of `points` in CSS pixels, a point being 1/72 inch and a pixel 1/96, with at most two decimals. `None` for a number that is no width a reader takes.
fn pixels(points: f64) -> Option<String> {
    (0.0..=MAX_LINE_POINTS).contains(&points).then(|| {
        let number = format!("{:.2}", points.abs() / 0.75);
        number.trim_end_matches('0').trim_end_matches('.').to_owned()
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mermaid/src/write/dress/tests.rs"]
mod tests;

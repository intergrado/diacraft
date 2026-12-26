//! The paints of the shape a drawing goes on: which inks of the drawing its own cells paint.

use diacraft_doc::{Shape, Value};

use super::{DrawnPath, Ink, Layer, Stroke};

/// The thinnest line a width is said against, in inches.
const THINNEST: f64 = 1e-6;

/// Two widths of a line that differ by no more than this share are one (as the importer has it).
const SAME_WIDTH: f64 = 0.12;

/// The paints of the shape a drawing goes on.
#[derive(Clone, Copy, Debug)]
pub(super) struct Own {
    /// The colours of its fill and its line, `0xRRGGBB`, where its cells name one.
    fill: Option<u32>,
    line: Option<u32>,
    /// Whether it is filled at all.
    filled: bool,
    /// Whether its fill is the colour of its line: the fill paints the solid parts.
    fill_is_line: bool,
    /// Whether it draws a line at all, and whether that is dashed.
    lined: bool,
    dashed: bool,
    /// Whether it says how the ends of its line look.
    pub(super) capped: bool,
    /// The weight of its line in inches.
    weight: Option<f64>,
}

impl Own {
    pub(super) fn of(shape: &Shape) -> Own {
        let cell = |name: &str| shape.sheet.cell(name);
        let number = |name: &str| cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
        let colour = |name: &str| {
            let cell = cell(name)?;
            cell.formula.text().and_then(named).or_else(|| cell.value.as_ref().and_then(|value| named(value.text())))
        };
        let follows =
            cell("FillForegnd").and_then(|cell| cell.formula.text()).is_some_and(|text| text == "LineColor" || text.ends_with("!LineColor"));
        let (fill, line) = (colour("FillForegnd"), colour("LineColor"));
        // A line with no colour of its own is black in the default style.
        let fill_is_line = follows || (fill.is_some() && fill == line.or_else(|| cell("LineColor").is_none().then_some(0)));
        let (filled, pattern) = (number("FillPattern").is_none_or(|pattern| pattern != 0.0), number("LinePattern").unwrap_or(1.0));
        Own {
            fill,
            line,
            filled,
            fill_is_line,
            lined: pattern != 0.0,
            dashed: pattern > 1.0,
            capped: cell("LineCap").is_some(),
            weight: number("LineWeight"),
        }
    }

    /// The ink of the shape that a colour of the drawing is, else the ink itself.
    pub(super) fn named(&self, ink: Ink) -> Ink {
        match ink {
            Ink::Colour(colour) if self.line == Some(colour) => Ink::Line,
            Ink::Colour(colour) if self.fill == Some(colour) => Ink::Fill,
            other => other,
        }
    }

    /// What fills the areas of `layer`: nothing for the shape's fill where the shape has none, or has its line's colour for one (a circuit symbol).
    pub(super) fn fill_of(&self, layer: &Layer) -> Option<Ink> {
        let ink = self.named(layer.fill?);
        (ink != Ink::Fill || (self.filled && !self.fill_is_line)).then_some(ink)
    }

    /// Whether the shape's own cells paint `path` of `layer`.
    pub(super) fn paints(&self, layer: &Layer, path: &DrawnPath) -> bool {
        let fill = self.fill_of(layer).filter(|_| path.fill).is_none_or(|ink| match ink {
            Ink::Fill => true,
            Ink::Line => self.filled && self.fill_is_line,
            Ink::Colour(_) => false,
        });
        let line = layer.line.filter(|_| path.line).is_none_or(|stroke| self.draws_as(stroke) && self.share_of_line(stroke) == Some(1.0));
        fill && line
    }

    /// Whether the pattern of the shape's own line is that of `stroke`.
    pub(super) fn draws_as(&self, stroke: Stroke) -> bool {
        self.lined && stroke.dashed == self.dashed
    }

    /// The width of `stroke` as a share of the shape's own line, where it is drawn in that line's colour.
    pub(super) fn share_of_line(&self, stroke: Stroke) -> Option<f64> {
        match (stroke.ink, self.named(stroke.ink)) {
            (Ink::Line, _) => Some(stroke.width),
            (_, Ink::Line) => {
                let share = stroke.width / self.weight.filter(|own| *own > THINNEST)?;
                Some(if (share - 1.0).abs() <= SAME_WIDTH { 1.0 } else { share })
            }
            _ => None,
        }
    }
}

/// The colour `text` names, where it is one: `RGB(r,g,b)`, `#rrggbb`, 0 and 1 for black and white, or what `THEMEVAL` gives with no theme.
fn named(text: &str) -> Option<u32> {
    let text = text.trim();
    if let Some(inside) = text.strip_prefix("THEMEVAL(").and_then(|rest| rest.strip_suffix(')')) {
        return inside.split_once(',').and_then(|(_, without)| named(without));
    }
    if let Some(hex) = text.strip_prefix('#') {
        return (hex.len() == 6).then(|| u32::from_str_radix(hex, 16).ok()).flatten();
    }
    if let Some(inside) = text.strip_prefix("RGB(").and_then(|rest| rest.strip_suffix(')')) {
        let parts: Vec<u8> = inside.split(',').filter_map(|part| part.trim().parse().ok()).collect();
        let &[r, g, b] = parts.as_slice() else { return None };
        return Some(u32::from_be_bytes([0, r, g, b]));
    }
    match text {
        "0" => Some(0),
        "1" => Some(0x00ff_ffff),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/art/own/tests.rs"]
mod tests;

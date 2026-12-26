//! A colour as it looks on white paper.

use diacraft_engine::doc::{CellAddr, Document, SheetRef};
use diacraft_render::{CellValue, read_cell};

/// The lowest channel of a colour that white paper hides: the paper's own white, and a theme's near-white (`#fcfbf8`).
const PAPER_WHITE: u8 = 245;
/// The brightest a colour may be, of 255, that reads as black on paper.
const NEAR_BLACK: f64 = 64.0;
/// The darkest a colour may be, of 255, that stands out against a black part it lies on.
const LIGHT: f64 = 140.0;
/// The least the strongest and the weakest channel of a colour differ by for it to have a hue, where a grey has none.
const HUED: u8 = 32;
/// How far one channel may be from another's for two colours to be one.
const SAME: u8 = 2;

/// A colour as it looks on white paper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tone {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Tone {
    /// The paper's own white.
    pub const PAPER: Tone = Tone { r: 255, g: 255, b: 255 };

    /// The colour the cell `name` of the shape at `sheet` holds, read as the renderer reads it ([`read_cell`]): an index is one of the drawing's colours.
    pub(super) fn of(doc: &Document, sheet: &SheetRef, name: &str) -> Option<Tone> {
        let colour = match read_cell(doc, sheet, &CellAddr::direct(name)) {
            CellValue::Color(colour) => Some(colour),
            CellValue::Num(at) => {
                let at = if at.is_finite() && (0.0..1.0e9).contains(&at) { at.round() as i64 } else { 0 };
                doc.color(at).or_else(|| doc.color(0))
            }
            CellValue::Text(_) | CellValue::Missing => None,
        };
        colour.map(|c| Tone { r: c.r, g: c.g, b: c.b })
    }

    /// The colour laid over white paper at `opacity`, 0 to 1.
    pub(super) fn on_paper(self, opacity: f64) -> Tone {
        let over = |channel: u8| (255.0 - (255.0 - f64::from(channel)) * opacity).round().clamp(0.0, 255.0) as u8;
        Tone { r: over(self.r), g: over(self.g), b: over(self.b) }
    }

    fn brightness(self) -> f64 {
        0.299 * f64::from(self.r) + 0.587 * f64::from(self.g) + 0.114 * f64::from(self.b)
    }

    /// Whether white paper hides it.
    pub fn is_paper(self) -> bool {
        self.r.min(self.g).min(self.b) >= PAPER_WHITE
    }

    /// Whether it reads as black on paper.
    pub fn is_near_black(self) -> bool {
        self.brightness() <= NEAR_BLACK
    }

    /// Whether it stands out against a black part it lies on.
    pub fn is_light(self) -> bool {
        self.brightness() >= LIGHT
    }

    /// Whether the two are one colour.
    pub fn is(self, other: Tone) -> bool {
        self.r.abs_diff(other.r) <= SAME && self.g.abs_diff(other.g) <= SAME && self.b.abs_diff(other.b) <= SAME
    }

    /// Where the colour stands on the wheel, 0 to 1; `None` for a grey.
    pub fn hue(self) -> Option<f64> {
        let (r, g, b) = (f64::from(self.r), f64::from(self.g), f64::from(self.b));
        let (most, least) = (self.r.max(self.g).max(self.b), self.r.min(self.g).min(self.b));
        let span = most.abs_diff(least);
        if span < HUED {
            return None;
        }
        let sixths = if most == self.r {
            (g - b) / f64::from(span)
        } else if most == self.g {
            2.0 + (b - r) / f64::from(span)
        } else {
            4.0 + (r - g) / f64::from(span)
        };
        Some((sixths / 6.0).rem_euclid(1.0))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/scene/dress/tone/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/ui-egui/src/edit/scene/dress/tone/kani_proofs.rs"]
mod kani_proofs;

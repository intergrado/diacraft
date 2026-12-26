//! A place under a group's words, and what is seen there.

use diacraft_calc::Rgb;
use diacraft_color::Rgba;
use kurbo::Point;

/// A place behind which no more than this share shows through is settled.
const HIDDEN: f64 = 1.0 / 255.0;

/// A place under the words, and what is seen there of what was laid on it so far.
pub(super) struct Place {
    /// In the group's own frame.
    pub(super) at: Point,
    /// Red, green and blue, each from 0 to 255 by the share it is seen with.
    seen: [f64; 3],
    /// The share of what lies behind that shows through.
    through: f64,
    /// Whether what is seen there is no one colour: a hatch, a picture, or a member past the limits.
    pub(super) unknown: bool,
}

impl Place {
    pub(super) fn new(at: Point) -> Place {
        Place { at, seen: [0.0; 3], through: 1.0, unknown: false }
    }

    pub(super) fn settled(&self) -> bool {
        self.unknown || self.through <= HIDDEN
    }

    /// Lays `colour` behind what is seen already.
    pub(super) fn lay(&mut self, colour: Rgba) {
        let alpha = f64::from(colour.a) / 255.0;
        for (seen, channel) in self.seen.iter_mut().zip([colour.r, colour.g, colour.b]) {
            *seen += self.through * alpha * f64::from(channel);
        }
        self.through *= 1.0 - alpha;
    }

    /// The colour seen on the paper, `None` where it is not known.
    pub(super) fn ground(&self) -> Option<Rgb> {
        let [r, g, b] = self.seen.map(|seen| (seen + self.through * 255.0).round().clamp(0.0, 255.0) as u8);
        (!self.unknown).then_some(Rgb { r, g, b })
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/lettering/text/group_words/place/tests.rs"]
mod tests;

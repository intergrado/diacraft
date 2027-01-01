//! A picture's crop, `fo:clip`: what its `rect(top, right, bottom, left)` says is cut from each side of the picture at its own size, and the box
//! of the picture in the frame that shows what remains.

use crate::read::values::units;

use super::own_size::INCH;

/// The least the remainder of a side may be, in micrometres.
const LEAST_LEFT: f64 = 1.0;

/// The four lengths, in micrometres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Crop {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

/// What a `fo:clip` says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Clip {
    /// No crop: four zero lengths, or a value that LibreOffice passes over.
    Nothing,
    /// A length that has a unit and no number that reads.
    Unreadable,
    Cut(Crop),
}

impl Crop {
    /// What the attribute `said` is. Commas and blanks both part the lengths. A value that is not `rect(…)` of four lengths with a unit is passed over.
    pub(crate) fn parse(said: &str) -> Clip {
        let Some(inner) = said.trim().strip_prefix("rect(").and_then(|rest| rest.strip_suffix(')')) else { return Clip::Nothing };
        let mut words = inner.split(|c: char| c == ',' || c.is_ascii_whitespace()).filter(|w| !w.is_empty());
        let four = [words.next(), words.next(), words.next(), words.next()];
        let [Some(top), Some(right), Some(bottom), Some(left)] = four else { return Clip::Nothing };
        if words.next().is_some() {
            return Clip::Nothing;
        }
        let mut lengths = [0.0; 4];
        let mut unreadable = false;
        for (length, word) in lengths.iter_mut().zip([top, right, bottom, left]) {
            match units::length(word) {
                Some(read) => *length = read.inches * INCH,
                None if looks_like_a_length(word) => unreadable = true,
                None => return Clip::Nothing,
            }
        }
        match lengths {
            _ if unreadable => Clip::Unreadable,
            [0.0, 0.0, 0.0, 0.0] => Clip::Nothing,
            [top, right, bottom, left] => Clip::Cut(Crop { top, right, bottom, left }),
        }
    }

    /// The box that shows what remains of a picture of the size `[width, height]` (micrometres), as shares of the frame: its width, the place of its left edge, its
    /// height and the place of its lower edge (`ImgWidth`, `ImgOffsetX`, `ImgHeight`, `ImgOffsetY`). `None` when nothing remains.
    pub(crate) fn shares(&self, [width, height]: [u32; 2]) -> Option<[f64; 4]> {
        let (width, height) = (f64::from(width), f64::from(height));
        let (across, down) = (width - self.left - self.right, height - self.top - self.bottom);
        (across >= LEAST_LEFT && down >= LEAST_LEFT).then_some([width / across, -self.left / across, height / down, -self.bottom / down])
    }

    /// The crop that makes the box of the shares `[ImgWidth, ImgOffsetX, ImgHeight, ImgOffsetY]` of a picture of the size `[width, height]`. `None` for a box with no
    /// width or height to divide by.
    pub(crate) fn of_shares([iw, ix, ih, iy]: [f64; 4], [width, height]: [u32; 2]) -> Option<Crop> {
        if !(iw > 0.0 && ih > 0.0) {
            return None;
        }
        let (across, down) = (f64::from(width) / iw, f64::from(height) / ih);
        let crop = Crop { top: (ih + iy - 1.0) * down, right: (iw + ix - 1.0) * across, bottom: -iy * down, left: -ix * across };
        [crop.top, crop.right, crop.bottom, crop.left].iter().all(|v| v.is_finite()).then_some(crop)
    }
}

/// Whether a word that is no length was meant as one: a unit of length after something that begins as a number.
fn looks_like_a_length(word: &str) -> bool {
    ["cm", "mm", "in", "pt", "pc", "px"]
        .iter()
        .any(|unit| word.strip_suffix(unit).is_some_and(|number| number.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '.')))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/package/picturetype/crop/tests.rs"]
mod tests;

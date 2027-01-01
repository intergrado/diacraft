//! The keys that draw.io draws a fill of marks by (S-R69), the fill pattern they open as, and the keys that a pattern is saved as (of
//!). **One reading for both ways**: a style of a file that is opened, and the row of a drawing that anyone may have written.

use std::f64::consts::FRAC_PI_4;

use super::keys::parse_decimal;
use super::{Key, Style};
use crate::read::decode::trim_js;

/// The `User` row that keeps the keys of a fill of marks as the file had them (M-KEEP), `key=value` joined by `;`.
pub static FILL_MARKS_ROW: &str = "drawio_fill_style";

/// The words of `fillStyle` that draw marks. Any other is a solid fill.
const WORDS: [&str; 6] = ["hatch", "cross-hatch", "dashed", "dots", "zigzag", "zigzag-line"];

/// The values of `fillStyle` and the three keys that shape its marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FillMarks<'a> {
    word: &'static str,
    gap: Option<&'a str>,
    angle: Option<&'a str>,
    weight: Option<&'a str>,
}

/// The directions that the lines of DiaCraft's patterns have.
#[derive(Clone, Copy, Debug)]
enum Lines {
    Rising,
    Level,
    Falling,
    Upright,
}

impl<'a> FillMarks<'a> {
    /// The marks of the four values: `None` for a `fillStyle` that draws none. A value of the other three is held only when it is a decimal number or `auto`.
    pub fn new(fill_style: Option<&str>, gap: Option<&'a str>, angle: Option<&'a str>, weight: Option<&'a str>) -> Option<FillMarks<'a>> {
        let word = WORDS.into_iter().find(|word| fill_style == Some(*word))?;
        Some(FillMarks { word, gap: held(gap), angle: held(angle), weight: held(weight) })
    }

    /// The marks the style draws its fill with: `None` with `sketch=1`, whose look these keys then tune (S-R38), and for a stroke of the pen, which `fillStyle` does not reach.
    pub fn of_style(style: &'a Style) -> Option<FillMarks<'a>> {
        if style.flag(Key::Sketch) || style.flag(Key::LineShape) {
            return None;
        }
        let text = |key| style.text(key);
        FillMarks::new(text(Key::FillStyle), text(Key::HachureGap), text(Key::HachureAngle), text(Key::FillWeight))
    }

    /// The marks of the text of a [`FILL_MARKS_ROW`]: the four keys alone, the last of each.
    pub fn of_row(row: &'a str) -> Option<FillMarks<'a>> {
        let value = |key: Key| {
            row.split(';').filter_map(|pair| pair.split_once('=')).filter(|(name, _)| *name == key.name()).map(|(_, value)| value).next_back()
        };
        FillMarks::new(value(Key::FillStyle), value(Key::HachureGap), value(Key::HachureAngle), value(Key::FillWeight))
    }

    /// The keys with their values, in the order they are written.
    pub fn pairs(&self) -> impl Iterator<Item = (&'static str, &'a str)> {
        [(Key::FillStyle, Some(self.word)), (Key::HachureGap, self.gap), (Key::HachureAngle, self.angle), (Key::FillWeight, self.weight)]
            .into_iter()
            .filter_map(|(key, value)| Some((key.name(), value?)))
    }

    /// The text of the row.
    pub fn row_text(&self) -> String {
        self.pairs().map(|(key, value)| format!("{key}={value}")).collect::<Vec<_>>().join(";")
    }

    /// The fill pattern that is nearest to these marks on a shape whose line is `stroke` px wide.
    pub fn pattern(&self, stroke: f64) -> u8 {
        let stroke = if stroke.is_finite() { stroke.max(0.0) } else { 1.0 };
        let number = |value: Option<&str>| value.and_then(parse_decimal);
        let gap = number(self.gap).filter(|n| *n > 0.0);
        let weight = number(self.weight).filter(|n| *n > 0.0);
        let angle = number(self.angle);
        // With none of the three, draw.io takes its measures from the line's width; with one, the others have other values (S-R69).
        let tuned = gap.is_some() || angle.is_some() || weight.is_some();
        let (own_gap, own_weight, own_angle) = if tuned {
            ((4.0 * stroke).max(1.0), stroke / 2.0, -41.0)
        } else {
            match self.word {
                "cross-hatch" => (1.5 * (10.0 + 0.5 * stroke), 0.5 * stroke, -45.0),
                "dots" => (10.0 + stroke, (10.0 + stroke) / 2.0, -45.0),
                _ => (10.0 + 1.5 * stroke, 0.75 * stroke, -45.0),
            }
        };
        let gap = gap.map_or(own_gap, |gap| gap.max(1.0));
        let weight = weight.unwrap_or(own_weight);
        let lines = lines_at(angle.unwrap_or(own_angle));
        match self.word {
            "dots" => stipple(gap, weight.min(gap)),
            "cross-hatch" => cross_hatch(lines, gap),
            _ => hatch(lines, gap, weight),
        }
    }

    /// The keys a save writes for the fill pattern `pattern`; `None` for one that no key of draw.io's draws.
    pub fn of_pattern(pattern: u8) -> Option<FillMarks<'static>> {
        let (word, angle, gap, weight) = match pattern {
            2 => ("hatch", Some("-45"), "6", "1"),
            5 => ("hatch", Some("45"), "6", "1"),
            6 => ("hatch", Some("0"), "8", "1"),
            7 => ("hatch", Some("90"), "8", "1"),
            22 => ("hatch", Some("-45"), "3", "0.5"),
            21 => ("hatch", Some("45"), "3", "0.5"),
            19 => ("hatch", Some("0"), "4", "0.5"),
            20 => ("hatch", Some("90"), "4", "0.5"),
            16 => ("hatch", Some("-45"), "3", "1.5"),
            15 => ("hatch", Some("45"), "3", "1.5"),
            13 => ("hatch", Some("0"), "4", "2"),
            14 => ("hatch", Some("90"), "4", "2"),
            4 => ("cross-hatch", Some("-45"), "6", "1"),
            3 => ("cross-hatch", Some("0"), "8", "1"),
            23 => ("cross-hatch", Some("0"), "4", "0.5"),
            12 => ("dots", None, "4", "1.4"),
            11 => ("dots", None, "4", "2"),
            10 => ("dots", None, "4", "2.7"),
            9 | 17 | 24 => ("dots", None, "4", "3.2"),
            8 => ("dots", None, "4", "4"),
            18 => ("dots", None, "4", "3.5"),
            _ => return None,
        };
        Some(FillMarks { word, gap: Some(gap), angle, weight: Some(weight) })
    }
}

/// A value of the three keys that a row keeps: a decimal number as it is written, or `auto`.
fn held(value: Option<&str>) -> Option<&str> {
    value.map(trim_js).filter(|value| *value == "auto" || parse_decimal(value).is_some())
}

/// The nearest of the four directions to `degrees` clockwise from level, half a turn being none; 22.5 degrees from two of them takes the slanted one.
fn lines_at(degrees: f64) -> Lines {
    let degrees = degrees.rem_euclid(180.0);
    if !(22.5..=157.5).contains(&degrees) {
        Lines::Level
    } else if degrees <= 67.5 {
        Lines::Falling
    } else if degrees < 112.5 {
        Lines::Upright
    } else {
        Lines::Rising
    }
}

/// The pattern of lines of one direction, `gap` px from line to line and `weight` px thick: heavy from a third of the gap, fine when the gap is small.
fn hatch(lines: Lines, gap: f64, weight: f64) -> u8 {
    let (plain, fine, heavy, small) = match lines {
        Lines::Rising => (2, 22, 16, 4.4),
        Lines::Level => (6, 19, 13, 6.2),
        Lines::Falling => (5, 21, 15, 4.4),
        Lines::Upright => (7, 20, 14, 6.2),
    };
    if 3.0 * weight >= gap {
        heavy
    } else if gap < small {
        fine
    } else {
        plain
    }
}

/// The pattern of lines both ways: slanted, or level and upright.
fn cross_hatch(lines: Lines, gap: f64) -> u8 {
    match lines {
        Lines::Level | Lines::Upright if gap < 6.2 => 23,
        Lines::Level | Lines::Upright => 3,
        Lines::Rising | Lines::Falling => 4,
    }
}

/// The stipple for dots `wide` px in rows and columns `gap` px apart, by the share of the ground that they cover.
fn stipple(gap: f64, wide: f64) -> u8 {
    let ratio = wide / gap;
    match FRAC_PI_4 * ratio * ratio {
        share if share < 0.15 => 12,
        share if share < 0.275 => 11,
        share if share < 0.425 => 10,
        share if share < 0.675 => 9,
        _ => 8,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mxfile/src/style/fill_marks/tests.rs"]
mod tests;

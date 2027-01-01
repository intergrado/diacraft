//! The formatting that the control words of rich text put in force, for the characters and for the paragraph, as a group holds it.

use super::tables::Tables;
use crate::formatting::{Align, Case, Direction, LineSpacing, Position, TextFormat, TextPaint};

/// Twips to the inch and twips to the point.
const TWIPS_PER_INCH: f64 = 1_440.0;
const TWIPS_PER_POINT: f64 = 20.0;

/// The most an indent is, in inches, and the most space before or after a paragraph is, in points: what the Text dialog takes.
const MAX_INCHES: f64 = 100.0;
const MAX_SPACE_POINTS: f64 = 7_200.0;

/// The `\sl` of one line, the share of the size that one line of a word processor is, and the most a share is.
const SINGLE_LINE: f64 = 240.0;
const SINGLE_PERCENT: f64 = 120.0;
const MAX_PERCENT: f64 = 1_000.0;

/// The most half points `\fs` is read as: 1,000 points.
const MAX_HALF_POINTS: i64 = 2_000;

/// The words of a character: all that `\plain` puts back.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Letters {
    bold: bool,
    italic: bool,
    /// 0 none, 1 single, 2 double.
    under: u8,
    through: u8,
    caps: bool,
    small_caps: bool,
    /// 1 raised, 2 lowered.
    place: u8,
    /// Hidden words (`\v`) and words taken out of a tracked document (`\deleted`).
    hidden: bool,
    deleted: bool,
    half_points: Option<i64>,
    font: Option<i64>,
    color: Option<usize>,
}

/// The words of a paragraph: all that `\pard` puts back. Lengths are twips.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Lines {
    align: Option<Align>,
    rtl: bool,
    left: i64,
    right: i64,
    first: i64,
    /// The indents at the start and end of a line, `\lin` and `\rin`, where given.
    start: Option<i64>,
    end: Option<i64>,
    before: i64,
    after: i64,
    line: i64,
    multiple: bool,
}

/// The formatting in force.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Style {
    letters: Letters,
    lines: Lines,
}

impl Style {
    /// Takes in a control word; those that format nothing change nothing. `number` is the word's, `font` of the group.
    pub(super) fn word(&mut self, name: &str, number: Option<i64>) {
        // A word with no number turns its format on, and with 0 off.
        let on = number != Some(0);
        let value = number.unwrap_or(0);
        match name {
            "plain" => self.letters = Letters::default(),
            "pard" => self.lines = Lines::default(),
            "b" => self.letters.bold = on,
            "i" => self.letters.italic = on,
            "ul" => self.letters.under = u8::from(on),
            "ulnone" => self.letters.under = 0,
            "uldb" => self.letters.under = if on { 2 } else { 0 },
            "strike" => self.letters.through = u8::from(on),
            "striked" => self.letters.through = if on { 2 } else { 0 },
            "caps" => self.letters.caps = on,
            "scaps" => self.letters.small_caps = on,
            "super" => self.letters.place = u8::from(on),
            "sub" => self.letters.place = if on { 2 } else { 0 },
            "nosupersub" => self.letters.place = 0,
            "v" => self.letters.hidden = on,
            "deleted" => self.letters.deleted = on,
            "fs" => self.letters.half_points = (value > 0).then_some(value.min(MAX_HALF_POINTS)),
            "f" => self.letters.font = number,
            "cf" => self.letters.color = usize::try_from(value).ok(),
            "ql" => self.lines.align = Some(Align::Left),
            "qc" => self.lines.align = Some(Align::Center),
            "qr" => self.lines.align = Some(Align::Right),
            "qj" => self.lines.align = Some(Align::Justify),
            "qd" => self.lines.align = Some(Align::Distributed),
            "rtlpar" => self.lines.rtl = true,
            "ltrpar" => self.lines.rtl = false,
            "li" => self.lines.left = value,
            "ri" => self.lines.right = value,
            "fi" => self.lines.first = value,
            "lin" => self.lines.start = Some(value),
            "rin" => self.lines.end = Some(value),
            "sb" => self.lines.before = value,
            "sa" => self.lines.after = value,
            "sl" => self.lines.line = value,
            "slmult" => self.lines.multiple = value == 1,
            _ => {}
        }
    }

    /// Whether the words in force show: a hidden word and a deleted one are no words of the document.
    pub(super) fn shows(&self) -> bool {
        !self.letters.hidden && !self.letters.deleted
    }

    /// The same formatting with no face named: for a character that stands for one a symbol face draws.
    pub(super) fn without_face(mut self) -> Style {
        self.letters.font = None;
        self
    }

    /// The format of a character, with its face and color from `tables`.
    pub(super) fn run_format(&self, tables: &Tables) -> TextFormat {
        let letters = self.letters;
        let case = if letters.caps { Some(Case::AllCaps) } else { letters.small_caps.then_some(Case::SmallCaps) };
        let position = match letters.place {
            1 => Some(Position::Superscript),
            2 => Some(Position::Subscript),
            _ => None,
        };
        TextFormat {
            font: letters.font.and_then(|font| tables.face(font)),
            size: letters.half_points.map(half_of),
            bold: letters.bold.then_some(true),
            italic: letters.italic.then_some(true),
            underline: (letters.under == 1).then_some(true),
            double_underline: (letters.under == 2).then_some(true),
            strike: (letters.through == 1).then_some(true),
            double_strike: (letters.through == 2).then_some(true),
            color: letters.color.and_then(|at| tables.color(at)).map(TextPaint::Colour),
            case,
            position,
            ..TextFormat::default()
        }
    }

    /// The format of a paragraph, each setting that is not the default.
    pub(super) fn paragraph_format(&self) -> TextFormat {
        let lines = self.lines;
        // `\ql` is the start of a line and `\qr` its end, the other way round from the sides of a right-to-left one.
        let align = lines.align.map(|align| match (align, lines.rtl) {
            (Align::Left, true) => Align::Right,
            (Align::Right, true) => Align::Left,
            (align, _) => align,
        });
        // `\li` and `\ri` are the sides of the page; a right-to-left line starts on the right.
        let (start, end) = if lines.rtl {
            (lines.start.unwrap_or(lines.right), lines.end.unwrap_or(lines.left))
        } else {
            (lines.start.unwrap_or(lines.left), lines.end.unwrap_or(lines.right))
        };
        TextFormat {
            align,
            direction: lines.rtl.then_some(Direction::RightToLeft),
            ind_left: inches(start),
            ind_right: inches(end),
            ind_first: inches(lines.first),
            space_before: space(lines.before),
            space_after: space(lines.after),
            line: line_of(lines.line, lines.multiple),
            ..TextFormat::default()
        }
    }
}

/// The size in points of `half` half points.
#[expect(clippy::cast_precision_loss, reason = "the half points are 1 to 2,000, exact in f64")]
fn half_of(half: i64) -> f64 {
    half as f64 / 2.0
}

/// An indent of `twips` in inches, `None` for none.
#[expect(clippy::cast_precision_loss, reason = "a number of rich text has at most ten digits, exact in f64")]
fn inches(twips: i64) -> Option<f64> {
    (twips != 0).then(|| (twips as f64 / TWIPS_PER_INCH).clamp(-MAX_INCHES, MAX_INCHES))
}

/// Space of `twips` in points, `None` for none or a negative one.
#[expect(clippy::cast_precision_loss, reason = "a number of rich text has at most ten digits, exact in f64")]
fn space(twips: i64) -> Option<f64> {
    (twips > 0).then(|| (twips as f64 / TWIPS_PER_POINT).min(MAX_SPACE_POINTS))
}

/// The line spacing of `\sl`: with `\slmult1` a multiple of the font's line, else a height, exact where it is negative; `None` for none and for one line.
#[expect(clippy::cast_precision_loss, reason = "a number of rich text has at most ten digits, exact in f64")]
fn line_of(line: i64, multiple: bool) -> Option<LineSpacing> {
    if line == 0 {
        return None;
    }
    if !multiple {
        let points = (line.unsigned_abs() as f64 / TWIPS_PER_POINT).min(MAX_SPACE_POINTS);
        return (points > 0.0).then_some(LineSpacing::Points(points));
    }
    let percent = (line as f64 * SINGLE_PERCENT / SINGLE_LINE).clamp(0.0, MAX_PERCENT);
    (percent > 0.0 && (percent - SINGLE_PERCENT).abs() >= 0.5).then_some(LineSpacing::Percent(percent))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/external/rtf/style/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/io/external/rtf/style/kani_proofs.rs"]
mod kani_proofs;

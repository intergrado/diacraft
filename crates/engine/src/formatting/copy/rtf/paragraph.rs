//! The control words of a paragraph's indents, spacing and tab stops, each written only where it is not the default.

use super::super::para::Para;
use super::super::units::twips;
use crate::formatting::settings::{LineSpacing, TabAlign};

/// A line of Rich Text Format's spacing rule that stands for 100 percent of the font's line.
const SINGLE_LINE: f64 = 240.0;

/// The percentage of the largest size that is one line of a word processor: the spacing of a paragraph that sets none.
const SINGLE_PERCENT: f64 = 120.0;

/// Adds `word` with `value` where the value is not 0.
fn put(words: &mut String, word: &str, value: i64) {
    if value != 0 {
        words.push_str(word);
        words.push_str(&value.to_string());
    }
}

/// `\sl` and `\slmult` of a line spacing: a multiple of the font's line, or an exact height (a negative distance).
#[expect(clippy::cast_possible_truncation, reason = "a share is at most 1,000 percent and a height at most 7,200 points")]
fn line_words(words: &mut String, line: LineSpacing) {
    match line {
        LineSpacing::Percent(percent) => {
            words.push_str(&format!("\\sl{}\\slmult1", (SINGLE_LINE * percent / SINGLE_PERCENT).round() as i64));
        }
        LineSpacing::Points(height) => words.push_str(&format!("\\sl-{}\\slmult0", (height * 20.0).round() as i64)),
    }
}

/// The control word that comes before the place of a tab stop, for a stop that is not to the left.
fn tab_word(align: TabAlign) -> &'static str {
    match align {
        TabAlign::Left => "",
        TabAlign::Center => "\\tqc",
        TabAlign::Right => "\\tqr",
        TabAlign::Decimal => "\\tqdec",
    }
}

/// The words of `paragraph` that follow its alignment.
pub(super) fn words(paragraph: &Para) -> String {
    let mut words = String::new();
    let (left, right) = paragraph.sides();
    put(&mut words, "\\li", twips(left));
    put(&mut words, "\\ri", twips(right));
    put(&mut words, "\\fi", twips(paragraph.indent_first));
    // `\li` and `\ri` are the sides of the page; `\lin` and `\rin` are the start and the end of a line, which a right-to-left one has the other way round.
    if paragraph.rtl {
        put(&mut words, "\\lin", twips(paragraph.indent_start));
        put(&mut words, "\\rin", twips(paragraph.indent_end));
    }
    put(&mut words, "\\sb", twips(paragraph.before));
    put(&mut words, "\\sa", twips(paragraph.after));
    if let Some(line) = paragraph.own_line() {
        line_words(&mut words, line);
    }
    // A stop at 0 is at the margin, where no tab is needed, and `\tq` words would be left for the next one.
    for stop in paragraph.tabs.iter().filter(|stop| twips(stop.position) > 0) {
        words.push_str(tab_word(stop.align));
        put(&mut words, "\\tx", twips(stop.position));
    }
    words
}

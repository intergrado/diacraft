//! How a person's numbers are written and read in the window: with the decimal mark of the person's region.
//!
//! The region is the system's, and not the window's language: a person in Germany who sets the window to English still writes `2,5 in`. The programs hand it in once
//! ([`DiacraftApp::with_region`](crate::DiacraftApp::with_region)), and a window that is not told writes as the United States do. As the language is, the format is said
//! before each frame, so that the functions that make a text need no window.
//!
//! - [`regional`] is for a text that a person reads: `2.5 in` is `2,5 in` where the mark is the comma. [`grouped`] and [`with_decimals`] write an amount to be read
//!   alone, with the marks of thousands too.
//! - [`with_regional_lengths`] is for a sentence, such as a refusal of the engine, which may hold a version or a name too: only a number before a unit has the mark.
//! - [`universal`] is for a text that a person typed: the comma and the point are both the mark there, and a mark of thousands is never read. In a formula, a text that
//!   begins with an equals sign, the semicolon parts the arguments. The readers of the boxes are in `panes/measure.rs`.
//! - [`data_shown`] and [`data_typed`] are for a value of Shape Data, where an amount of money has marks of thousands (`data_value.rs`).
//!
//! What is no person's field keeps the point: files, the clipboard, the commands of programs and their answers (`window.state` gives [`universal`] of what a box
//! holds), the log, and every formula, where a comma parts the arguments. `docs/commands/window.md`, "The decimal mark", gives the rules.

mod data_value;

pub(crate) use data_value::{data_shown, data_told, data_typed, refused_amount, refused_value};

use std::borrow::Cow;
use std::ops::Range;
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use diacraft_i18n::{Digits, Format, Region};

/// How the person of the window that draws now writes numbers ([`follow`]): nothing before a window is told a region.
static PERSON: RwLock<Option<Arc<Format>>> = RwLock::new(None);

/// How a window that is told no region writes them: as the United States do.
static UNTOLD: LazyLock<Arc<Format>> = LazyLock::new(|| format_of(&Region::default()));

/// The mark between the whole part of a number and its decimals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DecimalMark {
    Point,
    Comma,
}

impl DecimalMark {
    /// The mark that `format` writes. One that is neither of the two (a person may set any) is the point.
    fn of(format: &Format) -> DecimalMark {
        if format.separators().0 == ',' { DecimalMark::Comma } else { DecimalMark::Point }
    }

    /// `text` with this mark in each of its decimal numbers. The full stop of a unit (`3 ft. 6 in.`) stays, and so does a run of digits with two marks.
    fn regional(self, text: &str) -> Cow<'_, str> {
        if self == DecimalMark::Point { Cow::Borrowed(text) } else { replaced(text, ('.', ','), |run, at| at > 0 && at + 1 < run.len()) }
    }

    /// `typed` with a point in each number that is written with this mark, for a reader that knows the point alone. What is no such number stays, so that the reader
    /// refuses it with the words it has for it. So does a text that calls a function and is no formula, which every box refuses.
    fn universal(self, typed: &str) -> Cow<'_, str> {
        if self == DecimalMark::Point {
            return Cow::Borrowed(typed);
        }
        if typed.trim_start().starts_with('=') {
            return Cow::Owned(formula_universal(typed));
        }
        if calls_a_function(typed) {
            return Cow::Borrowed(typed);
        }
        replaced(typed, (',', '.'), |run, at| {
            let before = typed.get(..run.start).unwrap_or_default().trim_end();
            let after = typed.get(run.end..).unwrap_or_default();
            match (at > 0, at + 1 < run.len()) {
                (true, true) => true,
                // `,5` where a number begins. After a unit it parts two lengths: `5',6"`.
                (false, true) => before.is_empty() || before.ends_with(['+', '-', '\u{2212}', '*', '\u{d7}', '/', '\u{f7}', '(']),
                // `5,` at the end, before the decimals are typed.
                (true, false) => after.trim().is_empty(),
                (false, false) => false,
            }
        })
    }
}

/// The format a person of `region` writes numbers in, in the digits 0 to 9, with the marks the system sets where it does.
pub(super) fn format_of(region: &Region) -> Arc<Format> {
    Arc::new(Format::new(region, Digits::Latin))
}

/// Writes and reads the numbers of the frame that comes in `format`.
pub(super) fn follow(format: Option<Arc<Format>>) {
    *PERSON.write().unwrap_or_else(PoisonError::into_inner) = format;
}

/// How the person of the window that draws now writes numbers.
pub(crate) fn person() -> Arc<Format> {
    let told = PERSON.read().unwrap_or_else(PoisonError::into_inner);
    Arc::clone(told.as_ref().unwrap_or(&UNTOLD))
}

/// `text` as a person reads it: a text of the window's own whose numbers have the point, with no name or other word that has a point between two digits.
pub(crate) fn regional(text: impl Into<String>) -> String {
    let text = text.into();
    if let Cow::Owned(marked) = now().regional(&text) { marked } else { text }
}

/// `words`, a sentence, with the mark on each number that stands before a unit: `1.5 mm`, `8.5 by 11 inches`. Any other number may be a version or a part of a name, and
/// stays. So does all that stands between quotation marks.
pub(crate) fn with_regional_lengths(words: &str) -> Cow<'_, str> {
    if now() == DecimalMark::Point { Cow::Borrowed(words) } else { lengths_marked(words) }
}

/// What a box holds, as a person typed or reads it, with the point for the decimal mark.
pub(crate) fn universal(typed: &str) -> Cow<'_, str> {
    now().universal(typed)
}

/// A whole number that a person reads, with the marks of thousands: `6,000`.
pub(crate) fn grouped(n: u64) -> String {
    person().integer(n)
}

/// A number that a person reads, with the marks of thousands and `places` decimals: `1,234.50`.
pub(crate) fn with_decimals(n: f64, places: usize) -> String {
    person().number(n, places)
}

/// The mark of the window that draws now.
fn now() -> DecimalMark {
    DecimalMark::of(&person())
}

/// Whether `text` has a word directly before an opening bracket: `MAX(1,2)`.
fn calls_a_function(text: &str) -> bool {
    text.split('(').rev().skip(1).any(|before| before.ends_with(char::is_alphabetic))
}

/// `formula`, typed where the mark is the comma, with the marks of the engine: a semicolon parts two arguments, a comma between two digits of a number is its decimal mark,
/// and any other comma parts two arguments, so that a formula copied from the ShapeSheet works. A name (`Scratch.X1`) is no number, and a text between quotation marks stays.
fn formula_universal(formula: &str) -> String {
    let mut out = String::with_capacity(formula.len());
    let (mut in_text, mut in_a_name) = (false, false);
    let mut before = ' ';
    let mut chars = formula.chars().peekable();
    while let Some(c) = chars.next() {
        in_text ^= c == '"';
        if !(before.is_alphanumeric() || matches!(before, '_' | '.')) {
            in_a_name = c.is_alphabetic() || c == '_';
        }
        out.push(match c {
            ';' if !in_text => ',',
            ',' if !in_text && !in_a_name && before.is_ascii_digit() && chars.peek().is_some_and(char::is_ascii_digit) => '.',
            other => other,
        });
        before = c;
    }
    out
}

/// [`with_regional_lengths`] where the mark is the comma.
fn lengths_marked(words: &str) -> Cow<'_, str> {
    replaced(words, ('.', ','), |run, at| {
        let is_number = at > 0 && at + 1 < run.len();
        is_number && !is_quoted(words.get(..run.start).unwrap_or_default()) && is_before_a_unit(words.get(run.end..).unwrap_or_default())
    })
}

/// Whether a quotation is open at the end of `before`.
fn is_quoted(before: &str) -> bool {
    let count = |mark: char| before.matches(mark).count();
    count('`') % 2 == 1 || count('"') % 2 == 1 || count('\u{201c}') > count('\u{201d}')
}

/// Whether `after` begins with a unit, or with a word that joins another number before a unit: the ` by 11 inches` of `8.5 by 11 inches`.
fn is_before_a_unit(after: &str) -> bool {
    let mut rest = after;
    loop {
        rest = rest.trim_start();
        let long = rest.find(|c: char| !c.is_alphabetic()).unwrap_or(rest.len());
        let (word, next) = rest.split_at_checked(long).unwrap_or((rest, ""));
        match word {
            "" => return rest.starts_with('%'),
            "mm" | "cm" | "ft" | "pt" | "deg" | "inches" | "millimeters" | "points" | "degrees" | "percent" => return true,
            // `in` is a unit where no other word of the sentence follows it than those that follow a length, and no ending of a file.
            "in" => {
                let is_ending = next.strip_prefix('.').is_some_and(|ending| ending.starts_with(char::is_alphanumeric));
                let following = next.trim_start().split(|c: char| !c.is_alphabetic()).next().unwrap_or_default();
                return !is_ending && matches!(following, "" | "to" | "by" | "x" | "and" | "or" | "of" | "apart");
            }
            "by" | "to" | "x" => {
                let number = next.trim_start();
                let digits = number.bytes().take_while(|b| b.is_ascii_digit() || is_mark(*b)).count();
                if digits == 0 {
                    return false;
                }
                rest = number.get(digits..).unwrap_or_default();
            }
            _ => return false,
        }
    }
}

fn is_mark(byte: u8) -> bool {
    matches!(byte, b'.' | b',')
}

/// `text` with the second mark of `marks` for the first, where it is the only mark in a run of digits and marks and `is_decimal` says so of the run (its place in
/// `text`) and of the mark's place in the run.
fn replaced(text: &str, (old, new): (char, char), is_decimal: impl Fn(&Range<usize>, usize) -> bool) -> Cow<'_, str> {
    let bytes = text.as_bytes();
    let mut out = String::new();
    // How much of `text` is in `out`, and the place that is looked at. A digit and a mark are one byte each, so every cut is between two characters.
    let (mut done, mut at) = (0, 0);
    while let Some(rest) = bytes.get(at..).filter(|rest| !rest.is_empty()) {
        let long = rest.iter().take_while(|b| b.is_ascii_digit() || is_mark(**b)).count();
        let run = at..at + long;
        at = run.end.max(at + 1);
        let digits = rest.get(..long).unwrap_or_default();
        let mut marks = digits.iter().enumerate().filter(|(_, b)| is_mark(**b));
        let (Some((place, mark)), None) = (marks.next(), marks.next()) else { continue };
        if char::from(*mark) == old && is_decimal(&run, place) {
            out.push_str(text.get(done..run.start + place).unwrap_or_default());
            out.push(new);
            done = run.start + place + 1;
        }
    }
    if done == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(text.get(done..).unwrap_or_default());
    Cow::Owned(out)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/i18n/numbers/tests.rs"]
mod tests;

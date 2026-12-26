//! One reader of characters for the pattern and for the text: the next character as a search compares it, and how much of the text it took.

use super::Options;
use super::width::{kana, voiced, width};

/// A character as a search compares it, and what of the text it took: one character, or two (a half-width letter and its sound mark).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Unit {
    pub ch: char,
    pub chars: usize,
    pub bytes: usize,
}

/// The character at the start of `rest`, folded as `options` says: the width first, then the Kana, then the case. It reads at most one
/// character ahead, for the sound mark of a half-width letter.
pub(super) fn read(rest: &str, options: Options) -> Option<Unit> {
    let mut ahead = rest.chars();
    let first = ahead.next()?;
    let pair = if options.match_width { None } else { ahead.next().and_then(|mark| voiced(first, mark).map(|letter| (letter, mark))) };
    let (mut ch, chars, bytes) = match pair {
        Some((letter, mark)) => (letter, 2, first.len_utf8().saturating_add(mark.len_utf8())),
        None => (if options.match_width { first } else { width(first) }, 1, first.len_utf8()),
    };
    if !options.match_kana {
        ch = kana(ch);
    }
    if !options.match_case {
        ch = lower(ch);
    }
    Some(Unit { ch, chars, bytes })
}

/// `c` in lower case when that is one character (so a match is character for character), else `c`.
fn lower(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(one), None) => one,
        _ => c,
    }
}

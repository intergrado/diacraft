//! What is taken out of a paragraph before craft-proof reads it, and how a long paragraph is cut.
//!
//! Han, kana and the rest of the East Asian script type are never checked, whatever the run's language, except Hangul in a run whose language is Korean.
//! A word over 64 characters is left alone. Each character taken out gives its place to a filler of the same count of bytes that is no letter and no white space,
//! so that every offset stays, the words round it stay apart, and two equal words with something taken out between them are not a repeated word.

use std::borrow::Cow;
use std::ops::Range;

use diacraft_fonts::script::{FontSlot, script_of, slot_of};

use crate::budget::MAX_WORD_CHARS;
use crate::check::Run;

/// The filler of a character of `len` bytes: a full stop, a middle dot, a bullet or a mahjong tile.
fn filler(len: usize) -> char {
    match len {
        1 => '.',
        2 => '\u{b7}',
        3 => '\u{2022}',
        _ => '\u{1f000}',
    }
}

/// Whether `c` is an East Asian letter or number (the `AsianFont` scripts).
pub(crate) fn is_east_asian(c: char) -> bool {
    slot_of(c) == FontSlot::Asian && c.is_alphanumeric()
}

/// Whether `c` is a Hangul letter: a syllable, a jamo or a halfwidth jamo.
fn is_hangul(c: char) -> bool {
    script_of(c) == Some(*b"Hang")
}

/// Whether the run that holds byte `at` is Korean.
fn in_korean_run(runs: &[Run], at: usize) -> bool {
    let i = runs.partition_point(|run| run.bytes.end <= at);
    runs.get(i).is_some_and(|run| run.bytes.start <= at && run.tag.as_ref().is_some_and(|tag| tag.primary() == "ko"))
}

/// Whether the East Asian letter `c` at byte `at` is taken out: all of them except Hangul in a Korean run.
fn masked_letter(c: char, at: usize, runs: &[Run]) -> bool {
    is_east_asian(c) && !(is_hangul(c) && in_korean_run(runs, at))
}

/// `text` with the East Asian letters to pass over and the over-long words taken out: the same count of bytes, character for character.
pub(crate) fn mask<'a>(text: &'a str, runs: &[Run]) -> Cow<'a, str> {
    let long: Vec<(usize, usize)> =
        craft_proof::words(text).into_iter().filter(|(a, b)| text.get(*a..*b).is_some_and(|w| w.chars().count() > MAX_WORD_CHARS)).collect();
    if long.is_empty() && !text.char_indices().any(|(at, c)| masked_letter(c, at, runs)) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut next = 0;
    for (at, c) in text.char_indices() {
        while long.get(next).is_some_and(|(_, end)| *end <= at) {
            next += 1;
        }
        let in_long = long.get(next).is_some_and(|(start, _)| *start <= at);
        out.push(if in_long || masked_letter(c, at, runs) { filler(c.len_utf8()) } else { c });
    }
    Cow::Owned(out)
}

/// The byte ranges of `text` in pieces of at most `max` bytes, each cut after white space where there is any and never inside a character.
pub(crate) fn pieces(text: &str, max: usize) -> impl Iterator<Item = Range<usize>> {
    let max = max.max(4);
    let mut start = 0;
    std::iter::from_fn(move || {
        if start >= text.len() {
            return None;
        }
        let mut end = start.saturating_add(max).min(text.len());
        if end < text.len() {
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            let cut = text.get(start..end).and_then(|piece| piece.char_indices().rev().find(|(_, c)| c.is_whitespace()));
            if let Some((at, c)) = cut
                && at > 0
            {
                end = start + at + c.len_utf8();
            }
        }
        let piece = start..end;
        start = end;
        Some(piece)
    })
}

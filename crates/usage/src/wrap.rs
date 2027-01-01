//! The breaking of a text's spans into lines: as the text breaks them, or at a width.

use unicode_width::UnicodeWidthStr;

use crate::spans::{Role, Spans};
use crate::wide::may_break;

/// A run a line cannot be broken in, and whether a blank stands before it.
struct Word<'a> {
    spaced: bool,
    pieces: Spans<'a>,
}

/// The lines of `spans` as the text breaks them.
pub(crate) fn as_written<'a>(spans: &[(Role, &'a str)]) -> Vec<Spans<'a>> {
    let mut lines: Vec<Spans<'a>> = vec![Vec::new()];
    for &(role, text) in spans {
        for (n, part) in text.split('\n').enumerate() {
            if n > 0 {
                lines.push(Vec::new());
            }
            if !part.is_empty()
                && let Some(line) = lines.last_mut()
            {
                line.push((role, part));
            }
        }
    }
    lines
}

/// `spans` broken into lines no wider than `width` columns, greedily, at blanks and between two wide characters. `first_used` columns of the first line and `rest_start` of each
/// later one are taken already (an indent, a label). A word wider than the room is put on a line of its own and left to overflow. With `keep_groups` a bracket group
/// (`[--out PATH]`) is one word.
pub(crate) fn wrapped<'a>(spans: &[(Role, &'a str)], first_used: usize, rest_start: usize, width: usize, keep_groups: bool) -> Vec<Spans<'a>> {
    let mut lines: Vec<Spans<'a>> = Vec::new();
    let mut line: Spans<'a> = Vec::new();
    let mut used = first_used;
    for word in words(spans, keep_groups) {
        let size: usize = word.pieces.iter().map(|(_, piece)| piece.width()).sum();
        if !line.is_empty() && used + usize::from(word.spaced) + size > width {
            lines.push(std::mem::take(&mut line));
            used = rest_start;
        }
        if !line.is_empty() && word.spaced {
            line.push((Role::Plain, " "));
            used += 1;
        }
        used += size;
        line.extend(word.pieces);
    }
    lines.push(line);
    lines
}

/// The words of `spans`: runs a line cannot be broken in, each in the pieces of the spans it crosses.
fn words<'a>(spans: &[(Role, &'a str)], keep_groups: bool) -> Vec<Word<'a>> {
    let mut words: Vec<Word<'a>> = Vec::new();
    let mut pieces: Spans<'a> = Vec::new();
    let mut spaced = false;
    let mut depth = 0usize;
    // The character before, none after a blank: a line may be broken between two characters that stand together.
    let mut before: Option<char> = None;
    for &(role, text) in spans {
        let mut start = 0;
        for (at, c) in text.char_indices() {
            match c {
                '[' if keep_groups => depth += 1,
                ']' if keep_groups => depth = depth.saturating_sub(1),
                _ => {}
            }
            let blank = c.is_whitespace() && depth == 0;
            let broken = depth == 0 && before.is_some_and(|last| may_break(last, c));
            if blank || broken {
                if start < at {
                    pieces.push((role, text.get(start..at).unwrap_or_default()));
                }
                if !pieces.is_empty() {
                    words.push(Word { spaced, pieces: std::mem::take(&mut pieces) });
                    spaced = false;
                }
                spaced |= blank;
                start = if blank { at + c.len_utf8() } else { at };
            }
            before = (!blank).then_some(c);
        }
        if start < text.len() {
            pieces.push((role, &text[start..]));
        }
    }
    if !pieces.is_empty() {
        words.push(Word { spaced, pieces });
    }
    words
}

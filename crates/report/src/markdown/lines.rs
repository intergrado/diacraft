//! The text as the shared reader is given it: marks that keep each line end, that count the pictures and that keep a picture's data unread. And the marks taken off again.

use std::borrow::Cow;

/// Stands before each picture, which the reader gives as its alternative text and no more. A noncharacter: no text means anything by it, so one that a text holds is left out.
const PICTURE: char = '\u{fdd0}';

/// Stands where the reader must not know a word: inside `data:`, so that it decodes no picture held in an address, and before a comment it would hide too much with. A
/// noncharacter too.
const HELD: char = '\u{fdd1}';

/// What stands at the end of a line whose end is to stay a line break: the reader joins other lines with a blank.
const PAD: &str = "  ";

/// `text` with one line feed for each line end, and without the characters this file marks with.
pub(super) fn with_line_feeds(text: &str) -> Cow<'_, str> {
    if !text.contains(['\r', PICTURE, HELD]) {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n").replace([PICTURE, HELD], ""))
}

/// `text`, whose line ends are line feeds, with the marks for the reader.
pub(super) fn marked(text: &str) -> String {
    let mut out = String::with_capacity(text.len().saturating_add(text.len() / 8));
    let last_end = text.rfind("-->");
    let mut start = 0usize;
    for line in text.split('\n') {
        if start > 0 {
            out.push('\n');
        }
        mark(line, greedy_comment(line, start, last_end), &mut out);
        if is_padded(line) {
            out.push_str(PAD);
        }
        start = start.saturating_add(line.len()).saturating_add(1);
    }
    out
}

/// `text` without the marks of [`marked`], but for the blanks at the ends of its lines.
pub(super) fn unmarked(text: &str) -> Cow<'_, str> {
    if text.contains([PICTURE, HELD]) { Cow::Owned(text.replace([PICTURE, HELD], "")) } else { Cow::Borrowed(text) }
}

/// The pictures in a text the reader gave. Where `![` is no picture, it gives both characters after the mark.
pub(super) fn pictures(text: &str) -> usize {
    text.match_indices(PICTURE).filter(|(at, mark)| !text.get(at.saturating_add(mark.len())..).is_some_and(|after| after.starts_with("!["))).count()
}

/// A line of a code block without the blanks that [`marked`] wrote after it.
pub(super) fn unpadded(line: &str) -> &str {
    line.strip_suffix(PAD).filter(|line| is_padded(line)).unwrap_or(line)
}

/// Whether blanks are written after `line`. Not where they would be a text of their own: after a line that is blank, or blank inside its quotes. And not after one backslash, which is a
/// line break by itself; two are a backslash, shown.
fn is_padded(line: &str) -> bool {
    line.contains(|c: char| c != '>' && !c.is_whitespace()) && (!line.ends_with('\\') || line.ends_with("\\\\"))
}

/// The place in `line` of a comment that hides more than itself. The reader takes the whole line of a comment that begins it, and all that follows one with no end, which is no comment.
/// `start` is the place of the line in the text, `last_end` that of the last end of a comment.
fn greedy_comment(line: &str, start: usize, last_end: Option<usize>) -> Option<usize> {
    let at = line.find("<!--")?;
    let has_end = last_end.is_some_and(|end| end > start.saturating_add(at));
    let has_text_after = line.get(at..).and_then(|rest| rest.split_once("-->")).is_some_and(|(_, after)| !after.trim().is_empty());
    (!has_end || has_text_after).then_some(at)
}

/// Writes `line` with its pictures, its `data:` addresses and the comment at `comment` marked.
fn mark(line: &str, comment: Option<usize>, out: &mut String) {
    let mut is_escaped = false;
    let mut from = 0;
    for (at, c) in line.char_indices() {
        let rest = line.get(at..).unwrap_or_default();
        let marked = match c {
            '<' if comment == Some(at) => Some((at, HELD)),
            '!' if !is_escaped && rest.starts_with("![") => Some((at, PICTURE)),
            // The backslash of `data\:` is taken off by the reader before it looks at the address.
            'd' => {
                rest.strip_prefix("data").filter(|after| after.starts_with([':', '\\'])).map(|after| (line.len().saturating_sub(after.len()), HELD))
            }
            _ => None,
        };
        if let Some((place, mark)) = marked {
            out.push_str(line.get(from..place).unwrap_or_default());
            out.push(mark);
            from = place;
        }
        is_escaped = c == '\\' && !is_escaped;
    }
    out.push_str(line.get(from..).unwrap_or_default());
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/report/src/markdown/lines/tests.rs"]
mod tests;

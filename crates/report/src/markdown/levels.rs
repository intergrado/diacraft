//! Counts the quotes and lists inside each other, line by line, as the shared reader opens them.

mod open;

use std::borrow::Cow;

use super::limits::MAX_LEVELS;
use open::Open;

/// The columns between two tab stops.
const TAB: usize = 4;

/// The blanks before a line that make it code, not a mark.
const CODE_INDENT: usize = 4;

/// The quotes and list items open at a line, the outermost first.
///
/// Marks in a code block count too: only a text that shows more than 32 of them at the start of a line is taken for a deeper one than it is.
#[derive(Default)]
pub(super) struct Levels {
    open: Vec<Open>,
}

/// The mark of a list item.
#[derive(Clone, Copy)]
struct Marker {
    /// The bytes of the mark.
    length: usize,
    /// Whether a list may begin with it on the line after a paragraph's.
    interrupts: bool,
}

impl Levels {
    /// Whether no more than [`MAX_LEVELS`] are open at any line of `text`.
    pub(super) fn fit(text: &str) -> bool {
        let mut levels = Levels::default();
        text.split('\n').all(|line| levels.takes(line))
    }

    /// Goes on with `line`, and says whether the levels open are within the limit.
    fn takes(&mut self, line: &str) -> bool {
        let line = with_blanks(line);
        let mut rest = self.go_on(&line);
        while let Some((open, inside)) = opened(rest) {
            if self.open.len() >= MAX_LEVELS {
                return false;
            }
            self.open.push(open);
            rest = inside;
        }
        true
    }

    /// Closes what `line` does not go on with, and gives the rest of the line inside what stays open.
    fn go_on<'a>(&mut self, line: &'a str) -> &'a str {
        let mut rest = line;
        let mut kept = 0usize;
        for open in &mut self.open {
            let Some(inside) = open.inside(rest) else { break };
            rest = inside;
            open.goes_on = !is_blank(rest);
            kept = kept.saturating_add(1);
        }
        self.open.truncate(kept);
        rest
    }
}

/// The quote or list item that begins at `line`, and what of the line stands inside it.
fn opened(line: &str) -> Option<(Open, &str)> {
    let before = indent(line);
    let text = line.trim_start_matches([' ', '\t']);
    if before >= CODE_INDENT || is_rule(text) {
        return None;
    }
    if text.starts_with('>') {
        let inside = quoted(text);
        return Some((Open { indent: None, goes_on: !is_blank(inside) }, inside));
    }
    let mark = marker(text)?;
    let after = text.get(mark.length..).unwrap_or_default();
    let start = before.saturating_add(mark.length);
    if is_blank(after) {
        return Some((Open { indent: Some(start.saturating_add(1)), goes_on: false }, ""));
    }
    let (columns, bytes) = gap(start, after);
    Some((Open { indent: Some(start.saturating_add(columns)), goes_on: true }, after.get(bytes..).unwrap_or_default()))
}

/// What of a quoted line stands after its mark and the blank that belongs to it.
fn quoted(text: &str) -> &str {
    let inside = text.strip_prefix('>').unwrap_or(text);
    inside.strip_prefix(' ').unwrap_or(inside)
}

/// The columns and the bytes of the gap between a list mark, which ends at column `start`, and its text. With more than four blanks the text is code, one blank after the mark.
fn gap(start: usize, after: &str) -> (usize, usize) {
    match indent(after) {
        blanks if blanks > CODE_INDENT => (1, 1),
        blanks if blanks < CODE_INDENT && after.get(blanks..).is_some_and(|rest| rest.starts_with('\t')) => {
            (blanks.saturating_add(TAB.saturating_sub(start.saturating_add(blanks) % TAB)), blanks.saturating_add(1))
        }
        blanks => (blanks, blanks),
    }
}

/// The mark of a list item that `text` begins with.
fn marker(text: &str) -> Option<Marker> {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let (length, is_first) = match digits {
        0 => (text.starts_with(['-', '+', '*']).then_some(1)?, true),
        1..=9 if text.get(digits..)?.starts_with(['.', ')']) => (digits.saturating_add(1), text.get(..digits)?.parse() == Ok(1u32)),
        _ => return None,
    };
    let after = text.get(length..)?;
    (after.is_empty() || after.starts_with([' ', '\t'])).then(|| Marker { length, interrupts: is_first && !is_blank(after) })
}

/// Whether `line` begins a block of its own right after a line of a paragraph.
fn interrupts(line: &str) -> bool {
    let text = line.trim_start_matches([' ', '\t']);
    indent(line) < CODE_INDENT
        && (text.starts_with('>')
            || text.starts_with("<!--")
            || is_heading(text)
            || is_fence(text)
            || is_rule(text)
            || marker(text).is_some_and(|mark| mark.interrupts))
}

fn is_heading(text: &str) -> bool {
    let after = text.trim_start_matches('#');
    (1..=6).contains(&text.len().saturating_sub(after.len())) && (after.is_empty() || after.starts_with([' ', '\t']))
}

fn is_fence(text: &str) -> bool {
    text.starts_with("~~~") || (text.starts_with("```") && !text.trim_start_matches('`').contains('`'))
}

/// Whether `text` is a line across the page: three or more of one of `*`, `-` and `_`, with blanks between them.
fn is_rule(text: &str) -> bool {
    let mut marks = text.chars().filter(|c| !matches!(c, ' ' | '\t'));
    match marks.next() {
        Some(first @ ('*' | '-' | '_')) => {
            marks.try_fold(1usize, |count, c| (c == first).then(|| count.saturating_add(1))).is_some_and(|count| count >= 3)
        }
        _ => false,
    }
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// The blanks a line starts with.
fn indent(line: &str) -> usize {
    line.len().saturating_sub(line.trim_start_matches(' ').len())
}

/// `line` with blanks for the tabs it starts with.
fn with_blanks(line: &str) -> Cow<'_, str> {
    let text = line.trim_start_matches([' ', '\t']);
    let before = line.get(..line.len().saturating_sub(text.len())).unwrap_or_default();
    if !before.contains('\t') {
        return Cow::Borrowed(line);
    }
    let columns = before
        .chars()
        .fold(0usize, |column, c| if c == '\t' { column.saturating_add(TAB.saturating_sub(column % TAB)) } else { column.saturating_add(1) });
    Cow::Owned(format!("{}{text}", " ".repeat(columns)))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/report/src/markdown/levels/tests.rs"]
mod tests;

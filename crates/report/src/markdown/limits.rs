//! The most a text may hold to be read as Markdown, judged before the reader sees it.

use super::levels::Levels;

/// The most characters.
const MAX_CHARS: usize = 65_536;

/// The most blocks; a code block is one.
pub(super) const MAX_BLOCKS: usize = 2_000;

/// The most quotes and lists inside each other. The reader shows deeper ones as one text, without a word.
pub(super) const MAX_LEVELS: usize = 32;

/// The most table cells.
pub(super) const MAX_CELLS: usize = 4_096;

/// The most table cells a text may seem to hold before it is read. The reader makes each cell before it can be counted, and a short text can ask for 260,000, which take 120 MB. A code
/// block may look like a table, so the room is more than [`MAX_CELLS`].
const MAX_SEEMING_CELLS: usize = 4 * MAX_CELLS;

/// The most columns the reader makes.
const MAX_COLUMNS: usize = 63;

/// The most bytes the reader may look through for the ends of comments that have none. It looks through the rest of a paragraph for each.
const MAX_COMMENT_BYTES: usize = 1 << 22;

/// Whether `text`, whose line ends are line feeds, is one to read as Markdown. The blocks and the cells are counted again when it has been read.
pub(super) fn may_be_read(text: &str) -> bool {
    text.chars().nth(MAX_CHARS).is_none()
        && open_comment_bytes(text) <= MAX_COMMENT_BYTES
        && seeming_cells(text) <= MAX_SEEMING_CELLS
        && Levels::fit(text)
}

/// What the reader looks through for the ends of the comments that are not closed in their paragraph.
fn open_comment_bytes(text: &str) -> usize {
    text.split("\n\n").fold(0, |sum, paragraph| {
        let open = paragraph.rfind("-->").and_then(|end| paragraph.get(end..)).unwrap_or(paragraph);
        open.matches("<!--").count().saturating_mul(open.len()).saturating_add(sum)
    })
}

/// The cells of what looks like a table: a line with a bar, a line of dashes under it, and each line with a bar after that.
fn seeming_cells(text: &str) -> usize {
    let mut cells = 0usize;
    let mut columns = 0;
    let mut has_bar = false;
    for line in text.split('\n') {
        columns = match columns_ruled(line) {
            Some(ruled) if has_bar => ruled,
            _ if line.contains('|') => columns,
            _ => 0,
        };
        cells = cells.saturating_add(columns);
        has_bar = line.contains('|');
    }
    cells
}

/// The columns, or one more, that a line of dashes under a table's head rules; none for another line.
fn columns_ruled(line: &str) -> Option<usize> {
    let line = line.trim_start_matches(['>', ' ', '\t']);
    let is_rule = line.contains('-') && line.chars().all(|c| matches!(c, '-' | ':' | '|') || c.is_whitespace());
    is_rule.then(|| line.matches('|').count().saturating_add(1).min(MAX_COLUMNS))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/report/src/markdown/limits/tests.rs"]
mod tests;

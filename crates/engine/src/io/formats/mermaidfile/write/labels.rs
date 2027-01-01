//! What a shape says, as it shows it: its own words or its master's, with fields as they read.

use diacraft_doc::{CellAddr, RowKey, ShapeRef, SheetRef, TextPart};
use diacraft_mermaid::MAX_LABEL_CHARS;

use crate::draw::{Reader, shown_parts_with, words_holder};

/// The most characters of a shape's words that are taken: past what a label keeps, whatever it drops.
const MOST_CHARS: usize = 4 * MAX_LABEL_CHARS;

/// The most rows of letters whose looks are compared: two that differ already tell it.
const MOST_ROWS: usize = 64;

/// The cells of a `Character` row that hold a number and show in a word.
const NUMBERS: [&str; 11] =
    ["Style", "Case", "Pos", "Size", "Strikethru", "DoubleStrikethrough", "DblUnderline", "Overline", "FontScale", "Letterspace", "ColorTrans"];

/// The cells of a `Character` row that hold a word or a color.
const WORDS: [&str; 3] = ["Font", "Color", "Highlight"];

/// The words of a shape.
#[derive(Debug, Default)]
pub(super) struct Label {
    /// The words with a line end between two lines, not trimmed.
    pub(super) text: String,
    /// Some of the words look other than the rest.
    pub(super) is_mixed: bool,
    /// The words are more than a label keeps.
    pub(super) is_cut: bool,
}

impl Label {
    /// The words the shape at `at` is known by (`draw::words_holder`).
    pub(super) fn of(reader: &Reader<'_>, at: &ShapeRef) -> Label {
        let at = &words_holder(reader, at);
        let parts = shown_parts_with(reader.worked(), at);
        let (mut text, mut taken, mut is_cut) = (String::new(), 0, false);
        let (mut row, mut rows) = (0, Vec::new());
        for part in parts.iter() {
            let words = match part {
                TextPart::Cp(ix) => {
                    row = *ix;
                    continue;
                }
                TextPart::Chars(words) | TextPart::Fld { text: words, .. } => words,
                _ => continue,
            };
            if rows.len() < MOST_ROWS && words.chars().any(|c| !c.is_whitespace()) && !rows.contains(&row) {
                rows.push(row);
            }
            for c in words.chars() {
                if taken == MOST_CHARS {
                    is_cut = true;
                    break;
                }
                text.push(if matches!(c, '\u{2028}' | '\u{2029}' | '\u{000b}') { '\n' } else { c });
                taken += 1;
            }
        }
        let is_cut = is_cut || kept_chars(&text) > MAX_LABEL_CHARS;
        Label { is_mixed: is_mixed(reader, at, &rows), is_cut, text }
    }

    /// Whether nothing of the words is shown.
    pub(super) fn is_blank(&self) -> bool {
        self.text.trim().is_empty()
    }
}

/// The characters a label keeps of `text`: without the blanks at the ends of its lines and without the empty lines before and after it.
fn kept_chars(text: &str) -> usize {
    let lines = text.trim().split('\n').map(|line| line.trim().chars().count() + 1);
    lines.sum::<usize>().saturating_sub(1)
}

/// Whether two of the rows of letters that the words take look different.
fn is_mixed(reader: &Reader<'_>, at: &ShapeRef, rows: &[u32]) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let look = |row: u32| {
        let addr = |name: &str| CellAddr::in_row("Character", None, RowKey::Ix(row), name);
        let numbers = NUMBERS.map(|name| reader.addr_number(&sheet, &addr(name)).to_bits());
        let words = WORDS.map(|name| {
            let addr = addr(name);
            reader.resolver().resolve(&sheet, &addr).and_then(|found| reader.worked().text_of(&sheet, &addr, &found))
        });
        (numbers, words)
    };
    let Some((&first, others)) = rows.split_first() else { return false };
    let held = look(first);
    others.iter().any(|&row| look(row) != held)
}

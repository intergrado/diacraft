//! What a walk of a text gathers for a range: the characters kept, the stretches of one run row in one paragraph, and the rows in force at each
//! paragraph's end.

use std::collections::HashSet;

use diacraft_doc::TextPart;

use crate::draw::MAX_TEXT_CHARS;

/// The most bytes of the whole text kept for where its words start: a text that long is not copied in rich form.
const MAX_WHOLE_BYTES: usize = 4 * MAX_TEXT_CHARS;

/// Characters of one `Character` row in one paragraph.
pub(super) struct Stretch {
    /// The paragraph, counted from the start of the text.
    pub(super) paragraph: usize,
    pub(super) row: u32,
    pub(super) text: String,
    /// The place of each character of `text` in [`Gathered::whole`].
    pub(super) places: Vec<usize>,
}

/// The rows in force where a paragraph ends: its `Paragraph` and `Tabs` rows, and the `Character` row there.
#[derive(Clone, Copy, Default)]
pub(super) struct End {
    pub(super) paragraph_row: u32,
    pub(super) tabs_row: u32,
    pub(super) run_row: u32,
}

/// What a walk of a text gathers for a range.
#[derive(Default)]
pub(super) struct Gathered {
    pub(super) plain: String,
    pub(super) stretches: Vec<Stretch>,
    /// The first and the last paragraph the range touches; `None` until a character of it is met.
    pub(super) paragraphs: Option<(usize, usize)>,
    /// What is in force at the end of each of them, in order.
    pub(super) ends: Vec<End>,
    /// How many characters were kept.
    pub(super) kept: usize,
    /// Every character of the text, its fields' values among them, up to [`MAX_WHOLE_BYTES`]: where a word starts is a question of the whole text.
    pub(super) whole: String,
    /// How many characters [`Gathered::whole`] has been offered.
    places: usize,
}

impl Gathered {
    /// One pass over the parts of a text for the characters `start..end`, `start` below `end` or both 0 for a text of no characters, taken whole.
    pub(super) fn of(parts: &[TextPart], start: usize, end: usize, total: usize) -> Gathered {
        let mut found = Gathered::default();
        let mut rows = End::default();
        let (mut at, mut paragraph) = (0_usize, 0_usize);
        for part in parts {
            match part {
                TextPart::Cp(ix) => rows.run_row = *ix,
                TextPart::Pp(ix) => rows.paragraph_row = *ix,
                TextPart::Tp(ix) => rows.tabs_row = *ix,
                TextPart::Fld { text, .. } => {
                    let covered = covers_field(at, start, end, total);
                    for c in text.chars() {
                        let place = found.seen(c);
                        if covered {
                            found.take(c, paragraph, rows.run_row, true, place);
                        }
                    }
                }
                TextPart::Chars(chars) => {
                    for c in chars.chars() {
                        let place = found.seen(c);
                        if (start..end).contains(&at) {
                            found.take(c, paragraph, rows.run_row, false, place);
                        }
                        if c == '\n' {
                            found.end_of(paragraph, rows);
                            paragraph = paragraph.saturating_add(1);
                        }
                        at = at.saturating_add(1);
                    }
                }
                _ => {}
            }
        }
        // The last paragraph has no line feed: the rows in force at the end of the text are its own.
        found.end_of(paragraph, rows);
        found
    }

    /// Whether the copy names more than `most` different rows of any of the three sections it reads: `Character` (those of the characters, and those where a
    /// paragraph ends, which the mark of an empty one takes), `Paragraph` and `Tabs`.
    pub(super) fn too_many_rows(&self, most: usize) -> bool {
        let runs = self.stretches.iter().map(|stretch| stretch.row).chain(self.ends.iter().map(|end| end.run_row));
        over(runs, most) || over(self.ends.iter().map(|end| end.paragraph_row), most) || over(self.ends.iter().map(|end| end.tabs_row), most)
    }

    /// Adds `c` to the whole text and gives its place there.
    fn seen(&mut self, c: char) -> usize {
        let place = self.places;
        self.places = self.places.saturating_add(1);
        if self.whole.len() < MAX_WHOLE_BYTES {
            self.whole.push(c);
        }
        place
    }

    /// A character of the range, or of a field it covers, in `paragraph` and set in the `Character` row `row`, at `place` in the whole text.
    fn take(&mut self, c: char, paragraph: usize, row: u32, field: bool, place: usize) {
        // What draws nothing is not copied.
        if !matches!(c, '\n' | '\t') && (c.is_control() || c == '\u{2029}') {
            return;
        }
        self.plain.push(c);
        self.kept = self.kept.saturating_add(1);
        let (first, last) = self.paragraphs.unwrap_or((paragraph, paragraph));
        // A line feed of the text ends its paragraph, and the one after it is touched. A field's is a break inside the paragraph.
        let ends = c == '\n' && !field;
        self.paragraphs = Some((first, last.max(if ends { paragraph.saturating_add(1) } else { paragraph })));
        if ends || self.kept > MAX_TEXT_CHARS {
            return;
        }
        let c = if c == '\n' { '\u{2028}' } else { c };
        match self.stretches.last_mut() {
            Some(stretch) if stretch.paragraph == paragraph && stretch.row == row => {
                stretch.text.push(c);
                stretch.places.push(place);
            }
            _ => self.stretches.push(Stretch { paragraph, row, text: c.to_string(), places: vec![place] }),
        }
    }

    /// The paragraph `paragraph` ends with the rows `rows` in force.
    fn end_of(&mut self, paragraph: usize, rows: End) {
        if self.paragraphs.is_some_and(|(first, last)| (first..=last).contains(&paragraph)) && self.ends.len() <= MAX_TEXT_CHARS {
            self.ends.push(rows);
        }
    }
}

/// Whether `rows` names more than `most` different rows, counted no further than one past it.
fn over(rows: impl Iterator<Item = u32>, most: usize) -> bool {
    let mut seen = HashSet::new();
    for row in rows {
        seen.insert(row);
        if seen.len() > most {
            return true;
        }
    }
    false
}

/// Whether the range `start..end` (not empty, or the whole of a text of no characters) of a text of `total` characters covers a field that stands before character
/// `at`: between two characters of the range, or at an end of the text the range reaches.
fn covers_field(at: usize, start: usize, end: usize, total: usize) -> bool {
    (at > start || (at == 0 && start == 0)) && (at < end || (at == total && end == total))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/formatting/copy/gathered/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/formatting/copy/gathered/kani_proofs.rs"]
mod kani_proofs;

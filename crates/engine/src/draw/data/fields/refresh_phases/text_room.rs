//! The room the fields of one shape's text have: the text, its characters and what each of its `fld`s shows, is at most what one text takes.

use std::collections::HashMap;

use diacraft_calc::rules::MAX_TEXT_BYTES;
use diacraft_doc::TextPart;

/// The `fld`s that name one row.
struct Named<'t> {
    times: usize,
    /// The bytes they show together.
    bytes: usize,
    /// What the first of them shows, and whether each of the others shows it too.
    first: &'t str,
    agree: bool,
}

/// What the fields of one shape's text show and take of the one text they are parts of. A refresh works each row out within what is left for it, and the walk that follows an edit asks within the
/// same room: a field that keeps its text is counted as it shows, and one that many `fld`s name takes its bytes once for each.
pub(crate) struct TextRoom<'t> {
    /// The bytes of the text as it stands.
    taken: usize,
    /// For each row a `fld` names.
    named: HashMap<u32, Named<'t>>,
}

impl<'t> TextRoom<'t> {
    /// The room of the text of `parts`, as it stands.
    pub(crate) fn of(parts: &'t [TextPart]) -> TextRoom<'t> {
        let mut named: HashMap<u32, Named<'t>> = HashMap::new();
        let mut taken = 0_usize;
        for part in parts {
            match part {
                TextPart::Fld { ix, text } => {
                    let row = named.entry(*ix).or_insert(Named { times: 0, bytes: 0, first: text.as_ref(), agree: true });
                    row.times += 1;
                    row.bytes = row.bytes.saturating_add(text.len());
                    row.agree &= row.first == text.as_ref();
                    taken = taken.saturating_add(text.len());
                }
                TextPart::Chars(chars) => taken = taken.saturating_add(chars.len()),
                _ => {}
            }
        }
        TextRoom { taken, named }
    }

    /// Whether every `fld` that names row `ix` shows `text`.
    pub(crate) fn all_show(&self, ix: u32, text: &str) -> bool {
        self.named.get(&ix).is_some_and(|row| row.agree && row.first == text)
    }

    /// The most bytes a new text of row `ix` may have, with the rest of the text as it stands.
    pub(crate) fn most(&self, ix: u32) -> usize {
        let (times, bytes) = self.named.get(&ix).map_or((1, 0), |row| (row.times, row.bytes));
        MAX_TEXT_BYTES.saturating_sub(self.taken.saturating_sub(bytes)) / times.max(1)
    }

    /// Each `fld` that names row `ix` shows a text of `bytes` bytes now.
    pub(crate) fn take(&mut self, ix: u32, bytes: usize) {
        if let Some(row) = self.named.get_mut(&ix) {
            let now = bytes.saturating_mul(row.times);
            self.taken = self.taken.saturating_sub(row.bytes).saturating_add(now);
            row.bytes = now;
        }
    }
}

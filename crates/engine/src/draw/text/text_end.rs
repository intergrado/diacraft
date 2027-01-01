//! Where a text ends for whoever edits it (ours; `docs/commands/text.md`).
//!
//! The last line feed of a text draws nothing and adds no line: it is the mark at the end of the text, which nearly every text of a `.vsdx` has, with a format of its
//! own. A person knows nothing of it. So **a text ends behind its last letter**: the characters that an editor shows and that a range counts are those before the mark, and what is put in at the end goes
//! before it. The mark stays through an edit. A text that an edit leaves with a line feed as its last character gets a mark behind it, or the empty line that the line feed starts would not be there.

use std::sync::Arc;

use diacraft_doc::TextPart;

use super::text_edit::{length_of, shows_something};

/// The parts of a text in two.
pub(crate) struct TextEnd {
    /// What a person edits.
    pub(crate) words: Vec<TextPart>,
    /// The mark at the end, a line feed, and the markers behind it. Nothing for a text without one.
    mark: Vec<TextPart>,
}

impl TextEnd {
    pub(crate) fn of(parts: &[TextPart]) -> TextEnd {
        let Some((at, before)) = last_feed(parts) else { return TextEnd { words: parts.to_vec(), mark: Vec::new() } };
        let mut words = parts.get(..at).unwrap_or_default().to_vec();
        if !before.is_empty() {
            words.push(TextPart::Chars(Arc::from(before)));
        }
        let mut mark = vec![TextPart::Chars(Arc::from("\n"))];
        mark.extend(parts.iter().skip(at.saturating_add(1)).cloned());
        TextEnd { words, mark }
    }

    /// The place `at` of the whole text as one of the words: the place behind the mark is the one before it.
    pub(crate) fn place(&self, at: usize) -> usize {
        before_the_mark(at, length_of(&self.words), !self.mark.is_empty())
    }

    /// The whole text once an edit has made its words `words`. A text of which nothing is left has no mark.
    pub(crate) fn around(&self, mut words: Vec<TextPart>) -> Vec<TextPart> {
        let Some((feed, behind)) = self.mark.split_first() else {
            if let Some((at, _)) = last_feed(&words) {
                add_feed(&mut words, at);
            }
            return words;
        };
        if shows_something(&words) {
            match words.last() {
                Some(TextPart::Chars(_)) => {
                    let last = words.len().saturating_sub(1);
                    add_feed(&mut words, last);
                }
                _ => words.push(feed.clone()),
            }
        }
        words.extend(behind.iter().cloned());
        words
    }
}

/// How many characters of the text `parts` a person edits, and how many it holds with its mark.
pub(crate) fn lengths(parts: &[TextPart]) -> (usize, usize) {
    let all = length_of(parts);
    (all.saturating_sub(usize::from(last_feed(parts).is_some())), all)
}

/// The place `at` of a text as one of its words, which end at `last`: the place one past them is theirs where a mark stands behind them.
fn before_the_mark(at: usize, last: usize, has_mark: bool) -> usize {
    if has_mark && at == last.saturating_add(1) { last } else { at }
}

/// The part that holds the line feed that ends a text, and its characters before that. `None` for a text that ends otherwise, in a field too.
fn last_feed(parts: &[TextPart]) -> Option<(usize, &str)> {
    let shows = |part: &TextPart| match part {
        TextPart::Chars(chars) => !chars.is_empty(),
        TextPart::Fld { .. } => true,
        _ => false,
    };
    let at = parts.iter().rposition(shows)?;
    match parts.get(at)? {
        TextPart::Chars(chars) => Some((at, chars.strip_suffix('\n')?)),
        _ => None,
    }
}

/// Puts a line feed behind the characters of the part at `at`.
fn add_feed(parts: &mut [TextPart], at: usize) {
    if let Some(TextPart::Chars(chars)) = parts.get_mut(at) {
        *chars = Arc::from(format!("{chars}\n"));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/text/text_end/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/text/text_end/kani_proofs.rs"]
mod kani_proofs;

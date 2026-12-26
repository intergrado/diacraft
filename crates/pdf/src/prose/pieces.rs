//! A long text cut into pieces that are laid out one after another, so that one piece is in memory at a time.

use diacraft_report::{Link, Run, Style as Marks};
use diacraft_text::cut_to;

/// The most characters of a piece: some four sheets of text.
pub(super) const PIECE_CHARS: usize = 16_384;

/// A stretch of a text with one set of marks.
#[derive(Clone, Copy, Debug)]
pub(super) struct Span<'r> {
    pub(super) text: &'r str,
    pub(super) marks: Marks,
    pub(super) link: Option<&'r Link>,
}

/// The pieces of a text, in order. A text without a character is one empty piece.
pub(super) struct Pieces<'r> {
    spans: Vec<Span<'r>>,
    most: usize,
    /// The span the next piece begins in, and the byte of it.
    at: usize,
    byte: usize,
    begun: bool,
}

impl<'r> Pieces<'r> {
    /// The pieces of `runs` after the text `lead`, each of at most `most` characters.
    pub(super) fn new(lead: &'r str, runs: &'r [Run], most: usize) -> Pieces<'r> {
        let lead = Some(Span { text: lead, marks: Marks::default(), link: None }).filter(|lead| !lead.text.is_empty());
        let spans = lead.into_iter().chain(runs.iter().map(|run| Span { text: &run.text, marks: run.style, link: run.link.as_ref() })).collect();
        Pieces { spans, most: most.max(1), at: 0, byte: 0, begun: false }
    }
}

impl<'r> Iterator for Pieces<'r> {
    type Item = Vec<Span<'r>>;

    fn next(&mut self) -> Option<Vec<Span<'r>>> {
        if self.begun && self.at >= self.spans.len() {
            return None;
        }
        self.begun = true;
        let mut piece = Vec::new();
        let mut room = self.most;
        while let Some(span) = self.spans.get(self.at) {
            let rest = span.text.get(self.byte..).unwrap_or_default();
            if rest.char_indices().nth(room).is_none() {
                // A run without a character counts too, so that a piece has no more runs than characters.
                room = room.saturating_sub(rest.chars().count().max(1));
                piece.push(Span { text: rest, ..*span });
                self.at = self.at.saturating_add(1);
                self.byte = 0;
            } else {
                let end = match gap(rest, room) {
                    Some(end) => end,
                    None if !piece.is_empty() => break,
                    None => start(rest, room),
                };
                piece.push(Span { text: rest.get(..end).unwrap_or_default(), ..*span });
                self.byte = self.byte.saturating_add(end);
                break;
            }
            if room == 0 {
                break;
            }
        }
        Some(piece)
    }
}

/// The byte after the last line feed in the first `most` characters of `text`, else after the last blank there; none when they hold neither.
fn gap(text: &str, most: usize) -> Option<usize> {
    let window = text.char_indices().nth(most).and_then(|(end, _)| text.get(..end))?;
    window.rfind('\n').map(|at| at.saturating_add(1)).or_else(|| {
        let (at, blank) = window.char_indices().rfind(|(_, c)| c.is_whitespace())?;
        Some(at.saturating_add(blank.len_utf8()))
    })
}

/// The bytes of the first `most` characters of `text`, without half of a letter and its marks unless that would leave nothing.
fn start(text: &str, most: usize) -> usize {
    match cut_to(text, most).len() {
        0 => text.char_indices().nth(most).map_or(text.len(), |(end, _)| end),
        end => end,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/pieces/tests.rs"]
mod tests;

//! A correction of the text as it was typed: the text before it and after it, and the letters it made.

use std::sync::Arc;

use diacraft_engine::Fix;
use diacraft_engine::formatting::{Position, TextFormat};

use super::box_formats::over;
use super::letter::Letter;
use super::piece::Piece;
use super::state::State;
use super::{Stretch, add, replaced, with_letters};

/// A correction of the text as it was typed.
#[derive(Clone)]
pub(super) struct Correction {
    /// The text with the character that asked for the correction.
    pub(super) before: State,
    /// The text the correction made of it.
    pub(super) after: State,
    /// The letters it put in or raised, as they stand in `after`: it is in force for as long as they do.
    letters: Vec<Piece>,
    /// The letters of the word it was made of, up to the character that asked for it.
    word: Vec<Piece>,
    /// What it put in the text.
    text: String,
}

impl Correction {
    /// The correction `fix` of the text `before`, which the character before the letter `caret` asked for. The letters it puts in are numbered from `born`. `None` where it changes nothing.
    pub(super) fn of(before: State, fix: &Fix, caret: usize, born: Letter) -> Option<Correction> {
        let count = fix.text.chars().count();
        let gone = Stretch { start: fix.from, end: fix.to.max(fix.from), count };
        let there: String = before.text.chars().skip(gone.start).take(gone.end.saturating_sub(gone.start)).collect();
        let puts_in = there != fix.text;
        let mut after = before.clone();
        if puts_in {
            after = State { text: Arc::from(fix.applied_to(&before.text)), pieces: replaced(&before.pieces, gone, born) };
        }
        // The letters it is in force with: those it put in, those it raised and what stands between them.
        let mut own = puts_in.then(|| (gone.start, gone.start.saturating_add(count)));
        if let Some((from, to)) = fix.superscript {
            after.pieces = with_letters(&after.pieces, from, to, raised);
            own = Some(own.map_or((from, to), |(start, end)| (start.min(from), end.max(to))));
        }
        if after == before {
            return None;
        }
        // One that only takes letters out is known by the character that asked for it.
        let typed = caret.saturating_sub(gone.end.saturating_sub(gone.start)).saturating_add(count);
        let (start, end) = own.filter(|(start, end)| start < end).unwrap_or((typed.saturating_sub(1), typed));
        let word = word_before(&before, gone.start, caret);
        Some(Correction { letters: after.letters(start, end), word, text: fix.text.clone(), before, after })
    }

    /// Whether the letters it made are all in the text `now`, as it made them.
    pub(super) fn stands_in(&self, now: &State) -> bool {
        now.holds(&self.letters)
    }

    /// Whether `other` makes the same of the very same letters.
    pub(super) fn is_again(&self, other: &Correction) -> bool {
        !self.word.is_empty() && self.word == other.word && self.text == other.text
    }

    /// Whether it leaves the letters what they are and only raises some.
    pub(super) fn only_raises(&self) -> bool {
        self.before.text == self.after.text
    }
}

/// The letters of `piece` raised above the line, in what else their format says.
fn raised(piece: Piece) -> Piece {
    let up = TextFormat { position: Some(Position::Superscript), ..TextFormat::default() };
    let format = over(piece.format.as_deref(), &up);
    piece.with(Some(Arc::new(format)))
}

/// The letters of `text` from the first of the word that holds the letter `at` up to the character before the letter `caret`, whatever their formats.
fn word_before(text: &State, at: usize, caret: usize) -> Vec<Piece> {
    let space = text.text.chars().take(at).enumerate().filter(|(_, letter)| letter.is_whitespace()).last();
    let start = space.map_or(0, |(space, _)| space.saturating_add(1));
    let mut word = Vec::new();
    for piece in text.letters(start, caret.saturating_sub(1)) {
        add(&mut word, piece.with(None));
    }
    word
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/ui-egui/src/edit/typing/text/typed/correction/tests.rs"]
mod tests;

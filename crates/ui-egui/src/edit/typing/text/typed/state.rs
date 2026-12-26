//! A text the box held and what it was made of, and what turns it into a later one.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_engine::formatting::TextFormat;

use super::box_formats::over;
use super::changes::Changes;
use super::letter::Letter;
use super::piece::Piece;
use super::{add, kept_whole};
use crate::edit::typing::text::{is_storable, storable};

/// A text the box held, and what it was made of.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct State {
    pub(super) text: Arc<str>,
    pub(super) pieces: Vec<Piece>,
}

/// Where the pieces of a text stand in it, by their first letters.
type Places<'a> = BTreeMap<Letter, (usize, &'a Piece)>;

impl State {
    /// The text a box opens on, with nothing typed.
    pub(super) fn opened_on(original: &Arc<str>) -> State {
        State { text: Arc::clone(original), pieces: kept_whole(original) }
    }

    /// The text as a file holds it, without the characters it cannot (`storable`).
    pub(super) fn stored(&self) -> State {
        if self.text.chars().all(is_storable) {
            return self.clone();
        }
        let mut pieces = Vec::with_capacity(self.pieces.len());
        let mut letters = self.text.chars();
        for piece in &self.pieces {
            let mut from = 0_usize;
            for (at, letter) in letters.by_ref().take(piece.count).enumerate() {
                if !is_storable(letter) {
                    add(&mut pieces, piece.part(from, at.saturating_sub(from)));
                    from = at.saturating_add(1);
                }
            }
            add(&mut pieces, piece.part(from, usize::MAX));
        }
        State { text: Arc::from(storable(&self.text)), pieces }
    }

    /// What the letters `start..end` are made of.
    pub(super) fn letters(&self, start: usize, end: usize) -> Vec<Piece> {
        let mut out = Vec::new();
        let mut at = 0_usize;
        for piece in &self.pieces {
            if at >= end {
                break;
            }
            let skip = start.saturating_sub(at);
            add(&mut out, piece.part(skip, end.saturating_sub(at.saturating_add(skip))));
            at = at.saturating_add(piece.count);
        }
        out
    }

    /// Whether the letters `letters` stand in the text, together, in their order and in their formats.
    pub(super) fn holds(&self, letters: &[Piece]) -> bool {
        let Some(first) = letters.first() else { return false };
        let count = letters.iter().fold(0_usize, |sum, piece| sum.saturating_add(piece.count));
        let mut at = 0_usize;
        for piece in &self.pieces {
            if let Some(skip) = piece.first.until(first.first).filter(|skip| *skip < piece.count) {
                let start = at.saturating_add(skip);
                return self.letters(start, start.saturating_add(count)) == letters;
            }
            at = at.saturating_add(piece.count);
        }
        false
    }

    /// The changes that make the text `next`, letter for letter, of this one. `None` where they would leave letters in another format than `next` has them in: a command gives a format and
    /// takes none away, and letters put in take one from those they stand by.
    pub(super) fn to(&self, next: &State) -> Option<Changes> {
        let mut at = 0_usize;
        let mut here = Places::new();
        for piece in &self.pieces {
            here.insert(piece.first, (at, piece));
            at = at.saturating_add(piece.count);
        }
        let mut pieces = Vec::with_capacity(next.pieces.len());
        for piece in &next.pieces {
            let mut rest = piece.clone();
            while rest.count > 0 {
                let part = met(&here, &rest)?;
                rest = rest.part(part.count.max(1), usize::MAX);
                add(&mut pieces, part);
            }
        }
        let changes = Changes::of(&self.text, &next.text, &pieces);
        self.comes_to(&changes, next).then_some(changes)
    }

    /// Whether `changes` leave the letters in the formats `next` has them in. Letters put in have that of the first they go in place of, else that of the one before them, else that of the
    /// first there is, and then what the changes format.
    fn comes_to(&self, changes: &Changes, next: &State) -> bool {
        let here = self.formats();
        let (edits, formats) = changes.on(&self.text);
        let mut out: Vec<Option<&TextFormat>> = Vec::with_capacity(here.len());
        let mut at = 0_usize;
        for edit in edits.iter() {
            let beside = if edit.start < edit.end { edit.start } else { edit.start.saturating_sub(1) };
            out.extend(here.get(at..edit.start).unwrap_or_default());
            out.extend(std::iter::repeat_n(here.get(beside).copied().flatten(), edit.text.chars().count()));
            at = edit.end;
        }
        out.extend(here.get(at..).unwrap_or_default());
        for range in formats {
            for format in out.get_mut(range.start..range.end).unwrap_or_default() {
                if !covers(&range.format, *format) {
                    return false;
                }
                *format = Some(&range.format);
            }
        }
        out == next.formats()
    }

    /// The format of each letter.
    fn formats(&self) -> Vec<Option<&TextFormat>> {
        self.pieces.iter().flat_map(|piece| std::iter::repeat_n(piece.format.as_deref(), piece.count)).collect()
    }
}

/// The first letters of `piece` that came as one: the ones that stand together among the letters of `here`, counted there and with no format where it is the one they have there, or the ones
/// that are not there. `None` for a letter of the shape's own that is not there: typed again it would not have the format it had.
fn met(here: &Places<'_>, piece: &Piece) -> Option<Piece> {
    let held = here.range(..=piece.first).next_back().and_then(|(first, (at, held))| {
        let skip = first.until(piece.first).filter(|skip| *skip < held.count)?;
        Some((at.saturating_add(skip), held.count.saturating_sub(skip), &held.format))
    });
    let Some((at, count, format)) = held else {
        let next = here.range(piece.first..).next().and_then(|(first, _)| piece.first.until(*first));
        return piece.is_typed().then(|| piece.part(0, next.unwrap_or(usize::MAX)));
    };
    let part = Piece { first: Letter::Kept(at), ..piece.part(0, count) };
    Some(if part.format == *format { part.with(None) } else { part })
}

/// Whether letters given the format `format` over the format `under` are left in `format` alone: it names all that `under` does.
fn covers(format: &TextFormat, under: Option<&TextFormat>) -> bool {
    under.is_none_or(|under| over(Some(under), format) == *format)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/ui-egui/src/edit/typing/text/typed/state/tests.rs"]
mod tests;

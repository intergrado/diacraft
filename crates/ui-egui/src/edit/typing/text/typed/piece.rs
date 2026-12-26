//! A stretch of the letters of the box's text that came one after the other.

use std::sync::Arc;

use diacraft_engine::formatting::TextFormat;

use super::letter::Letter;

/// A stretch of the letters of the box's text that came one after the other, all of them letters of the text the box opened on or all typed since.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Piece {
    /// The first of its letters. The others are the ones after it.
    pub(super) first: Letter,
    /// How many letters it has.
    pub(super) count: usize,
    /// The format its letters were typed with or a correction gave them: `None` where they have the one of the shape's text, or take that of the letters they stand by.
    pub(super) format: Option<Arc<TextFormat>>,
}

impl Piece {
    /// Whether its letters were typed since the box opened.
    pub(super) fn is_typed(&self) -> bool {
        matches!(self.first, Letter::New(_))
    }

    /// Its letters behind the first `skip`, `most` of them at most; a piece of no letters where there are none.
    pub(super) fn part(&self, skip: usize, most: usize) -> Piece {
        let skip = skip.min(self.count);
        Piece { first: self.first.after(skip), count: self.count.saturating_sub(skip).min(most), format: self.format.clone() }
    }

    /// Its letters with the format `format`.
    pub(super) fn with(self, format: Option<Arc<TextFormat>>) -> Piece {
        Piece { format, ..self }
    }

    /// Takes the letters of `next` in where they go on from its own. → whether they do.
    pub(super) fn goes_on(&mut self, next: &Piece) -> bool {
        let joins = self.first.after(self.count) == next.first && self.format == next.format;
        if joins {
            self.count = self.count.saturating_add(next.count);
        }
        joins
    }
}

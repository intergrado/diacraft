//! Notes and activations.

use super::{Drafted, NO_ID_MARKS, Parser, checked_id, refuse};
use crate::error::Refusal;
use crate::limits::{MAX_ACTIVATIONS, MAX_NOTES};
use crate::sequence::{Note, NotePlace, Step, statement};

/// Which way a note stands.
#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
    Over,
}

impl<'a> Parser<'a> {
    /// `note left of A: text`, `note right of A: text`, `note over A: text` or `note over A,B: text`.
    pub(super) fn note(&mut self, at: usize) -> Result<(), Refusal> {
        let side = self.side(at)?;
        let line = statement::take(&mut self.cursor);
        let Some((ids, text)) = line.split_once(':') else {
            return refuse(at, "a colon and the text are expected after the participants of a note");
        };
        if self.counts.notes >= MAX_NOTES {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_NOTES} notes")));
        }
        self.counts.notes = self.counts.notes.saturating_add(1);
        let (first, second) = note_ids(ids, side, at)?;
        let place = match (side, self.name(first, at)?) {
            (Side::Left, place) => NotePlace::LeftOf(place),
            (Side::Right, place) => NotePlace::RightOf(place),
            (Side::Over, place) => {
                let second = match second {
                    Some(second) => Some(self.name(second, at)?),
                    None => None,
                };
                NotePlace::Over(place, second)
            }
        };
        let label = self.text(text, first);
        self.steps.push(Drafted::Step(Step::Note(Note { place, label })));
        Ok(())
    }

    /// `left of`, `right of` or `over`, with the blanks after it.
    fn side(&mut self, at: usize) -> Result<Side, Refusal> {
        let word = statement::word(self.cursor.rest());
        let side = if word.eq_ignore_ascii_case("over") {
            Side::Over
        } else if word.eq_ignore_ascii_case("left") {
            Side::Left
        } else if word.eq_ignore_ascii_case("right") {
            Side::Right
        } else {
            return refuse(at, "left of, right of or over is expected after note");
        };
        self.cursor.take(word.len());
        self.cursor.skip_blanks();
        if !matches!(side, Side::Over) {
            let of = statement::word(self.cursor.rest());
            if !of.eq_ignore_ascii_case("of") {
                return refuse(at, "of is expected after left or right");
            }
            self.cursor.take(of.len());
            self.cursor.skip_blanks();
        }
        Ok(side)
    }

    pub(super) fn activate(&mut self, at: usize) -> Result<(), Refusal> {
        let id = checked_id(statement::take(&mut self.cursor), at, &NO_ID_MARKS, "a participant is expected after activate")?;
        self.open_bar(id, at)?;
        self.steps.push(Drafted::Bar { id, is_start: true });
        Ok(())
    }

    pub(super) fn deactivate(&mut self, at: usize) -> Result<(), Refusal> {
        let id = checked_id(statement::take(&mut self.cursor), at, &NO_ID_MARKS, "a participant is expected after deactivate")?;
        self.close_bar(id, at)?;
        self.steps.push(Drafted::Bar { id, is_start: false });
        Ok(())
    }

    /// Opens a bar on the lifeline of `id`, and refuses at byte `at` one past the most there are.
    pub(super) fn open_bar(&mut self, id: &'a str, at: usize) -> Result<(), Refusal> {
        if self.counts.activations >= MAX_ACTIVATIONS {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_ACTIVATIONS} activations")));
        }
        self.counts.activations = self.counts.activations.saturating_add(1);
        let open = self.bars.entry(id).or_default();
        *open = open.saturating_add(1);
        Ok(())
    }

    /// Closes the bar opened last on the lifeline of `id`, and refuses at byte `at` when none is open.
    pub(super) fn close_bar(&mut self, id: &str, at: usize) -> Result<(), Refusal> {
        match self.bars.get_mut(id).filter(|open| **open > 0) {
            Some(open) => {
                *open = open.saturating_sub(1);
                Ok(())
            }
            None => refuse(at, "there is no activation of this participant to end"),
        }
    }
}

/// The participants of a note: one, or two for one that stands over.
fn note_ids(ids: &str, side: Side, at: usize) -> Result<(&str, Option<&str>), Refusal> {
    let wanted = "a participant is expected in a note";
    let (first, second) = ids.split_once(',').map_or((ids, None), |(first, second)| (first, Some(second)));
    let first = checked_id(first, at, &NO_ID_MARKS, wanted)?;
    let Some(second) = second else { return Ok((first, None)) };
    if !matches!(side, Side::Over) {
        return refuse(at, "a note left or right of a lifeline has one participant");
    }
    if second.contains(',') {
        return refuse(at, "a note stands over one or two participants");
    }
    Ok((first, Some(checked_id(second, at, &NO_ID_MARKS, wanted)?)))
}

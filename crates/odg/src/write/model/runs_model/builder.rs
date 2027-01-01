//! The paragraphs being built from a text's parts.

use crate::ext::hidden_runs::{self, HIDDEN_ROW};
use crate::ext::line_breaks::{LineBreaks, first_break};
use crate::write::model::runs_model::ModelPara;
use crate::write::model::runs_model::ModelText;
use crate::write::model::runs_model::Piece;
use crate::write::model::runs_model::PieceKind;
use crate::write::model::runs_model::Stretch;
use crate::write::paragraphs::runs::{MOST_PARAGRAPHS, WORDS_PARAGRAPHS};

/// The paragraphs being built from a text's parts.
pub(super) struct Builder<'t> {
    pub(super) out: ModelText<'t>,
    pub(super) current: ModelPara<'t>,
    pub(super) closed: Vec<Stretch>,
    /// The rows in force: a `pp` holds until the next, and so does a `cp`, across paragraphs; the first paragraph and run are on row 0.
    pub(super) pp: u32,
    pub(super) cp: u32,
    /// The `Tabs` row in force (`tp`), which holds as `pp` does.
    pub(super) tp: u32,
    /// Where the run in force began in the paragraph being built, in characters.
    pub(super) run_start: usize,
    /// The line breaks of the text, whose two characters two parts may divide.
    pub(super) breaks: LineBreaks,
    pub(super) steps: u64,
}

impl<'t> Builder<'t> {
    /// Ends the paragraph being built: its last run is closed at its end.
    pub(super) fn finish(&mut self) -> Result<(), &'static str> {
        if self.out.paras.len() >= MOST_PARAGRAPHS {
            return Err(WORDS_PARAGRAPHS);
        }
        if self.current.count > self.run_start {
            self.closed.push(Stretch { start: self.run_start, end: self.current.count, row: self.cp });
        }
        self.steps = self.steps.saturating_add(self.closed.len() as u64 + 1);
        let mut para = std::mem::take(&mut self.current);
        self.current.tp = self.tp;
        para.pp = self.pp;
        para.end_row = self.cp;
        for stretch in self.closed.drain(..) {
            match para.stretches.last_mut() {
                Some(last) if last.row == stretch.row && last.end == stretch.start => last.end = stretch.end,
                _ => para.stretches.push(stretch),
            }
        }
        self.out.paras.push(para);
        self.run_start = 0;
        Ok(())
    }

    /// Ends the run in force and begins one on the row `row`.
    pub(super) fn switch_to(&mut self, row: u32) {
        if self.current.count > self.run_start {
            self.closed.push(Stretch { start: self.run_start, end: self.current.count, row: self.cp });
        }
        self.run_start = self.current.count;
        self.cp = row;
    }

    /// The words another program hid: a run of their own on the row in force, which says that they are hidden.
    pub(super) fn hidden(&mut self, words: &str) -> Result<(), &'static str> {
        let row = hidden_runs::row_of(self.cp);
        self.switch_to(row | HIDDEN_ROW);
        self.chars(words)?;
        self.switch_to(row);
        Ok(())
    }

    /// Characters on the row in force, **each line break ending the paragraph** ([`LineBreaks`]).
    pub(super) fn chars(&mut self, chars: &str) -> Result<(), &'static str> {
        let mut rest = self.breaks.rest_of(chars);
        while let Some(line) = first_break(rest) {
            push_text(&mut self.current, rest.get(..line.at).unwrap_or_default(), self.cp);
            self.out.carriage_returns |= line.carriage;
            rest = rest.get(line.end..).unwrap_or_default();
            self.finish()?;
        }
        push_text(&mut self.current, rest, self.cp);
        Ok(())
    }
}

/// Puts `piece` (no line break in it) on the end of `para`, as part of the piece the reader holds for the row `row`: one piece for a run of text on one row.
fn push_text(para: &mut ModelPara<'_>, piece: &str, row: u32) {
    if piece.is_empty() {
        return;
    }
    let start = para.chars.len();
    para.chars.push_str(piece);
    para.count = para.count.saturating_add(piece.chars().count());
    match para.pieces.last_mut() {
        Some(last) if last.kind == PieceKind::Text && last.row == row && last.bytes.1 == start => last.bytes.1 = para.chars.len(),
        _ => para.pieces.push(Piece { kind: PieceKind::Text, bytes: (start, para.chars.len()), row }),
    }
}

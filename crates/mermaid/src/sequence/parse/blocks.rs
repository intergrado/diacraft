//! Blocks, their sections and highlights, each closed by `end`.

use super::{Drafted, Open, Opened, Parser, refuse};
use crate::error::Refusal;
use crate::limits::MAX_SECTIONS;
use crate::sequence::{Block, Step, statement};

impl Parser<'_> {
    /// `loop`, `opt`, `alt`, `par`, `critical` or `break`, with its text.
    pub(super) fn block(&mut self, block: Block, at: usize) -> Result<(), Refusal> {
        self.may_open(at)?;
        let text = statement::take(&mut self.cursor);
        let label = self.text(text, "block");
        let step = self.steps.len();
        self.steps.push(Drafted::Step(Step::Open { block, label, is_divided: false }));
        self.open.push(Open { at, kind: Opened::Block { step, block } });
        Ok(())
    }

    /// `else`, `and` or `option`, which divides the innermost open block when that is a `divided` one; `misplaced` is what is said otherwise.
    pub(super) fn section(&mut self, divided: Block, at: usize, misplaced: &str) -> Result<(), Refusal> {
        let step = match self.open.last() {
            Some(Open { kind: Opened::Block { step, block }, .. }) if *block == divided => *step,
            _ => return refuse(at, misplaced),
        };
        if self.counts.sections >= MAX_SECTIONS {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_SECTIONS} sections")));
        }
        self.counts.sections = self.counts.sections.saturating_add(1);
        if let Some(Drafted::Step(Step::Open { is_divided, .. })) = self.steps.get_mut(step) {
            *is_divided = true;
        }
        let text = statement::take(&mut self.cursor);
        let label = self.text(text, "section");
        self.steps.push(Drafted::Step(Step::Section(label)));
        Ok(())
    }

    /// `rect colour`.
    pub(super) fn highlight(&mut self, at: usize) -> Result<(), Refusal> {
        self.may_open(at)?;
        let text = statement::take(&mut self.cursor).trim();
        let colour = if text.is_empty() { None } else { self.colour(text) };
        self.steps.push(Drafted::Step(Step::Highlight(colour)));
        self.open.push(Open { at, kind: Opened::Highlight });
        Ok(())
    }

    /// `end`, which closes the innermost block, highlight or box.
    pub(super) fn end(&mut self, at: usize) -> Result<(), Refusal> {
        match self.open.pop() {
            None => refuse(at, "this end closes nothing: no block or box is open"),
            Some(Open { kind: Opened::Box { .. }, .. }) => Ok(()),
            Some(_) => {
                self.steps.push(Drafted::Step(Step::Close));
                Ok(())
            }
        }
    }
}

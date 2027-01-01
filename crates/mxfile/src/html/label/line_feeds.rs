//! The line feeds of an HTML label (S-R26): unless its cell has `nl2Br=0`, draw.io writes each one of its text as a `br` before it reads the HTML.

use super::builder::Builder;
use crate::error::DrawioError;
use crate::html::{LINE_BREAK, PARA_STEPS, Para, ParaSpace};

impl Builder<'_, '_, '_> {
    /// Ends the HTML label of `text`. draw.io counts a line feed at the end of the value as one more line, where a `br` at the end of a block is none: the breaks that then end
    /// the last paragraph are kept, each as a paragraph of its own.
    pub(super) fn finish_label(&mut self, text: &str) {
        let ends_in_feed = self.opts.line_feeds_break && text.ends_with('\n');
        self.keeps_end_break |= ends_in_feed;
        // An element that is never ended ends here, so that the space below it counts.
        while !self.stack.is_empty() {
            self.pop_frame();
        }
        self.finish_paragraph();
        if ends_in_feed {
            self.end_breaks_to_lines();
        }
        let after = self.gap.take();
        if let Some(last) = self.paras.last_mut() {
            last.space.after = after;
        }
    }

    /// Makes an empty paragraph of each line that the breaks at the end of the last one make.
    fn end_breaks_to_lines(&mut self) {
        let Some(last) = self.paras.last_mut() else { return };
        let mut breaks = 0usize;
        while let Some(run) = last.runs.last_mut() {
            while run.text.ends_with(LINE_BREAK) {
                run.text.pop();
                breaks = breaks.saturating_add(1);
            }
            if !run.text.is_empty() {
                break;
            }
            last.runs.pop();
        }
        // A paragraph of breaks alone is that many empty lines, itself among them.
        let more = if last.runs.is_empty() { breaks.saturating_sub(1) } else { breaks };
        let space = ParaSpace { before: 0.0, after: 0.0, ..last.space };
        let empty = Para { align: last.align, runs: Vec::new(), direction: last.direction, space };
        self.owed = self.owed.saturating_add(u64::try_from(more).unwrap_or(u64::MAX).saturating_mul(PARA_STEPS));
        self.paras.extend(std::iter::repeat_n(empty, more));
    }

    /// A piece of the text between two tags, its line feeds as the cell takes them. A line feed inside a tag is no part of it.
    pub(super) fn token_text(&mut self, raw: &str) -> Result<(), DrawioError> {
        if !self.opts.line_feeds_break {
            return self.text(raw);
        }
        for (n, line) in raw.split('\n').enumerate() {
            if n > 0 {
                self.line_break();
            }
            self.text(line)?;
        }
        Ok(())
    }
}

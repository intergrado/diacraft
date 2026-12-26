//! What a person chooses about the paper, and how much of it a report may take.

/// The margin of a sheet in inches, when none is asked for.
const MARGIN: f64 = 0.8;

/// The most sheets a report takes: more is no document that a person reads or prints.
const MAX_SHEETS: usize = 10_000;

/// The most bytes of text laid out: more is hours of reading, and minutes of work.
const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;

/// What a report is laid out on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProseOptions {
    /// The paper.
    pub paper: Paper,
    /// The room round the text in inches. Less than 0 or no number counts as 0.8, and a quarter of the paper's short side is the most.
    pub margin: f64,
    /// The most sheets the report may take, at most 10,000.
    pub max_sheets: usize,
    /// The most bytes of text the report may hold, at most 16 MiB.
    pub max_text_bytes: usize,
}

/// A size of paper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Paper {
    /// 210 by 297 millimetres.
    #[default]
    A4,
    /// 8.5 by 11 inches.
    Letter,
}

impl ProseOptions {
    /// The width and the height of an upright sheet, in inches.
    pub(super) fn size(&self) -> (f64, f64) {
        match self.paper {
            Paper::A4 => (210.0 / 25.4, 297.0 / 25.4),
            Paper::Letter => (8.5, 11.0),
        }
    }

    /// The margin that is kept, in inches.
    pub(super) fn kept_margin(&self) -> f64 {
        let wanted = if self.margin.is_finite() && self.margin >= 0.0 { self.margin } else { MARGIN };
        wanted.min(self.size().0 / 4.0)
    }

    /// The most sheets, held to what any report may take.
    pub(super) fn most_sheets(&self) -> usize {
        self.max_sheets.min(MAX_SHEETS)
    }

    /// The most bytes of text, held to what any report may hold.
    pub(super) fn most_text(&self) -> usize {
        self.max_text_bytes.min(MAX_TEXT_BYTES)
    }
}

impl Default for ProseOptions {
    fn default() -> ProseOptions {
        ProseOptions { paper: Paper::A4, margin: MARGIN, max_sheets: MAX_SHEETS, max_text_bytes: MAX_TEXT_BYTES }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/prose_options/tests.rs"]
mod tests;

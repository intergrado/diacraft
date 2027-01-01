//! A paragraph, or the part of one the range covers.

use std::sync::Arc;

use super::super::Align;
use super::super::settings::{LineSpacing, TabStop};
use super::mark::Mark;
use super::piece::Piece;

/// The line spacing where no cell says: 120 percent of the size (`SpLine` -1.2).
const DEFAULT_LINE_PERCENT: f64 = 120.0;

/// A paragraph, or the part of one the range covers.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Para {
    pub(super) align: Align,
    pub(super) rtl: bool,
    /// `IndLeft`, the indent at the start of the lines, in paper inches.
    pub(super) indent_start: f64,
    /// `IndRight`, the indent at the end of the lines, in paper inches.
    pub(super) indent_end: f64,
    /// `IndFirst`, the indent of the first line from `indent_start`, in paper inches.
    pub(super) indent_first: f64,
    /// `SpBefore`, in paper inches.
    pub(super) before: f64,
    /// `SpAfter`, in paper inches.
    pub(super) after: f64,
    /// `SpLine`.
    pub(super) line: LineSpacing,
    /// The stops of the paragraph's `Tabs` row.
    pub(super) tabs: Arc<[TabStop]>,
    /// The mark of a bulleted paragraph.
    pub(super) mark: Option<Arc<Mark>>,
    pub(super) pieces: Vec<Piece>,
}

impl Para {
    /// The side the lines stand on. `HorzAlign` 0 is the start of a line, which is the right of a right-to-left one, and 2 its end.
    pub(super) fn side(&self) -> Align {
        match (self.align, self.rtl) {
            (Align::Left, true) => Align::Right,
            (Align::Right, true) => Align::Left,
            (align, _) => align,
        }
    }

    /// The indents on the left and on the right of the page: the start and the end of a right-to-left line are the other way round.
    pub(super) fn sides(&self) -> (f64, f64) {
        if self.rtl { (self.indent_end, self.indent_start) } else { (self.indent_start, self.indent_end) }
    }

    /// The line spacing where it is not the one a paragraph has without a cell.
    pub(super) fn own_line(&self) -> Option<LineSpacing> {
        match self.line {
            LineSpacing::Percent(percent) if (percent - DEFAULT_LINE_PERCENT).abs() < 0.01 => None,
            line => Some(line),
        }
    }

    /// Whether a character of the paragraph is a tab.
    pub(super) fn has_tab(&self) -> bool {
        self.pieces.iter().any(|piece| piece.text.contains('\t'))
    }
}

impl Default for Para {
    fn default() -> Para {
        Para {
            align: Align::Left,
            rtl: false,
            indent_start: 0.0,
            indent_end: 0.0,
            indent_first: 0.0,
            before: 0.0,
            after: 0.0,
            line: LineSpacing::Percent(DEFAULT_LINE_PERCENT),
            tabs: Vec::new().into(),
            mark: None,
            pieces: Vec::new(),
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/formatting/copy/para/kani_proofs.rs"]
mod kani_proofs;

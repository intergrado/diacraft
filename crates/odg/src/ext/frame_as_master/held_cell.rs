//! A cell of a shape's frame that has its formula from the master, and the value it has.

use super::FrameCell;
use crate::ext::as_master::value_text;

/// What stands in front of the name of a cell.
const CELL: &str = "c.";

/// A cell of a shape's frame that has its formula from the master, and the value it has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeldCell {
    pub(crate) cell: FrameCell,
    /// The value's text, which is not empty; `None` for a cell with no value.
    pub(crate) value: Option<String>,
}

impl HeldCell {
    /// Writes the token at the end of `out`. `None` for an empty text as the value, which the form has no place for.
    pub(super) fn write(&self, out: &mut String) -> Option<()> {
        out.push_str(CELL);
        out.push_str(self.cell.name());
        out.push('=');
        match self.value.as_deref() {
            None => out.push_str(value_text::NO_VALUE),
            Some("") => return None,
            Some(text) => value_text::push(out, text),
        }
        Some(())
    }

    /// The cell a token says, or `None` for a token that says none.
    pub(super) fn parse(token: &str) -> Option<HeldCell> {
        let (name, value) = token.strip_prefix(CELL)?.split_once('=')?;
        let cell = FrameCell::of(name)?;
        let value = match value {
            "" => return None,
            value_text::NO_VALUE => None,
            text => Some(value_text::read(text)?),
        };
        Some(HeldCell { cell, value })
    }
}

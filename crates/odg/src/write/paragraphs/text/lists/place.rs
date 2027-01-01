//! How the level of a list places a line's label, as far as the row of the line asks.

use super::rows::Indents;
use crate::read::values::label_widths::Widths;

/// How the level of a list places a line's label.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::write::paragraphs::text) enum LabelPlace {
    /// By its label alignment, or by nothing: these indents are the level's.
    Aligned(Indents),
    /// By widths: the paragraph's margin and indent say where the words are.
    Widths(Widths),
}

impl Default for LabelPlace {
    fn default() -> LabelPlace {
        LabelPlace::Aligned(Indents::default())
    }
}

impl From<Indents> for LabelPlace {
    fn from(indents: Indents) -> LabelPlace {
        LabelPlace::Aligned(indents)
    }
}

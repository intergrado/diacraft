//! A paragraph of the model: its characters, its paragraph row's style (`None` when the row has no cell) and its runs (empty when it has no run that is styled).

use crate::write::paragraphs::runs::Props;
use crate::write::paragraphs::runs::Run;
use crate::write::paragraphs::runs::agree;
use crate::write::paragraphs::runs::key_of;
use std::sync::Arc;

/// A paragraph of the model: its characters, its paragraph row's style (`None` when the row has no cell) and its runs (empty when it has no run that is
/// styled).
#[derive(Clone, Debug, Default)]
pub(crate) struct View {
    pub chars: String,
    pub pp: Option<Arc<Props>>,
    /// The `IX` of the paragraph's `Paragraph` row. Not part of what two paragraphs are the same by: the cells of the rows are.
    pub pp_row: u32,
    /// The `IX` of the `Tabs` row in force at the paragraph's first character. The stops it gives are part of the cells of `pp`.
    pub tp: u32,
    pub runs: Vec<Run>,
    /// The `IX` of the `Character` row of the paragraph's first character, which is that of all of it when no run is styled.
    pub row: u32,
    /// For a paragraph with no character: the `Character` row in force at its end (a marker in it, or the last one before it), which a file cannot hold (the reader
    /// makes no run of no character). Not part of what two paragraphs are the same by: it is what a save that would lose it asks about.
    pub empty: Option<Arc<Props>>,
    /// For the empty paragraph that a shape with no text keeps, while the shape's rows are what it says: the `Character` row its style gives. Characters put straight in the paragraph are on that
    /// row, with no span to say it. Not part of what two paragraphs are the same by.
    pub typed_on: Option<Arc<Props>>,
    /// The fields the model holds in the paragraph (a `fld` that lies wholly in it), in order: where the splice writer writes again the element of a field whose
    /// characters a refresh changed or that moved. Where each is and of what kind is part of what two paragraphs are the same by.
    pub fields: Vec<super::super::zero::FieldAt>,
}

impl View {
    /// Whether two paragraphs are the same to a save: the characters, the cells of the paragraph's row and each run's row, and the fields, each at its place and
    /// of its kind.
    pub(crate) fn same(&self, other: &View) -> bool {
        self.pp_same(other) && self.chars == other.chars && self.runs_same(other) && self.fields_same(other)
    }

    fn fields_same(&self, other: &View) -> bool {
        self.fields.len() == other.fields.len()
            && self.fields.iter().zip(&other.fields).all(|(a, b)| (a.at, a.len) == (b.at, b.len) && agree(a.kind, b.kind))
    }

    pub(crate) fn pp_same(&self, other: &View) -> bool {
        key_of(&self.pp) == key_of(&other.pp)
    }

    /// The runs, by their ends and the cells of their rows, the same in both.
    pub(crate) fn runs_same(&self, other: &View) -> bool {
        self.runs.len() == other.runs.len()
            && self.runs.iter().zip(&other.runs).all(|(a, b)| (a.start, a.end) == (b.start, b.end) && key_of(&a.props) == key_of(&b.props))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/view/tests.rs"]
mod tests;

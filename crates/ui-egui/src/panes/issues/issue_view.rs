//! One issue as the Issues pane keeps it.

use super::FixView;

/// One issue as the pane keeps it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IssueView {
    pub id: u32,
    pub rule: String,
    pub category: String,
    pub page: Option<u32>,
    pub shape: Option<u32>,
    pub ignored: bool,
    /// `issue` or `rule` where the issue is ignored, else empty.
    pub ignored_by: String,
    /// What the engine says is wrong with the issue's place (`shape not found`), else empty.
    pub note: String,
    pub fix: Option<FixView>,
}

impl IssueView {
    /// What the row says after its rule, and is dimmed for: the engine's note, but none for a deleted shape, whose row stays as it was.
    pub(super) fn row_note(&self) -> Option<&str> {
        (!self.note.is_empty() && self.note != diacraft_engine::validate::SHAPE_NOT_FOUND).then_some(self.note.as_str())
    }
}

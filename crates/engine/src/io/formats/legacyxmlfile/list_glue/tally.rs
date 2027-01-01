//! What the lists of connections make of the ends that no formula glues, told in the notes of the opening.

use diacraft_vdx::{Noted, Report, report};

/// What the lists make of the ends with no formula. The reader counted each such end once; the notes of the open tell those that are glued apart from those that
/// are not.
#[derive(Default)]
pub(super) struct Tally {
    /// Ends that the lists glue.
    pub(super) glued: u64,
    /// Of them, ends that the reader counted.
    pub(super) counted: u64,
    /// Ends that are not glued and that the reader did not count.
    pub(super) uncounted: u64,
    /// The names of the shapes with an end that is glued, and of those with an end that is not.
    pub(super) glued_cases: Vec<String>,
    pub(super) loose_cases: Vec<String>,
}

impl Tally {
    /// Puts the ends that the lists glue under their class in `report`, and the other ends that the reader counted under theirs.
    pub(super) fn tell(self, report: &mut Report) {
        let held = report.notes.remove(report::GLUE_UNSET).unwrap_or_default();
        let loose = held.count.saturating_sub(self.counted).saturating_add(self.uncounted);
        if self.glued > 0 {
            report.notes.insert(report::GLUE_UNSET, Noted { count: self.glued, cases: self.glued_cases });
        }
        if loose > 0 {
            let cases = if self.loose_cases.is_empty() { held.cases } else { self.loose_cases };
            report.notes.insert(report::GLUE_LOOSE, Noted { count: loose, cases });
        }
    }
}

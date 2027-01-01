//! What of the details is left out, as the person is told of it.

use crate::notes::{CASES_KEPT, Notes, case, class};

/// How much of a detail is left out, and the first cases: an element by its id and what of it is meant, and never a value.
#[derive(Debug, Default)]
pub(crate) struct Missed {
    count: u64,
    cases: Vec<String>,
}

impl Missed {
    /// Adds the attribute or the child `word` of the element called `id`.
    pub(crate) fn add(&mut self, id: &str, word: &str) {
        self.count = self.count.saturating_add(1);
        if self.cases.len() < CASES_KEPT {
            self.cases.push(case(id, word));
        }
    }

    /// Whether nothing is left out.
    pub(crate) fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Tells `notes` of all of it.
    pub(super) fn tell(&self, notes: &mut Notes) {
        self.cases.iter().for_each(|case| notes.add(class::DETAILS_LEFT_OUT, case));
        let told = u64::try_from(self.cases.len()).unwrap_or(u64::MAX);
        let more = self.count.saturating_sub(told);
        if more > 0 {
            notes.count(class::DETAILS_LEFT_OUT, more);
        }
    }
}

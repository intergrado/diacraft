//! What a read counts and tells as it goes.

use crate::budget::Budget;
use crate::notes::{Notes, class};
use crate::problem::Keeper;
use crate::{Error, Limits, Passed, ProblemCode, Work};

/// Memory of a name in a list, beside its text.
const NAME_BYTES: usize = 48;

/// What a read counts and tells as it goes: the memory it took, what it cost, the problems, the notes and the statements passed over.
#[derive(Debug)]
pub(crate) struct Ledger {
    pub(crate) budget: Budget,
    pub(crate) work: Work,
    pub(crate) problems: Keeper,
    pub(crate) notes: Notes,
    pub(crate) passed: Passed,
}

impl Ledger {
    pub(crate) fn new(limits: &Limits) -> Ledger {
        Ledger {
            budget: Budget::new(limits),
            work: Work::default(),
            problems: Keeper::new(limits.problems),
            notes: Notes::default(),
            passed: Passed::default(),
        }
    }

    /// Tells a problem at byte `at` in its table, with what was found there.
    pub(crate) fn tell(&mut self, at: usize, code: ProblemCode, table: Option<&str>, found: &str) {
        self.problems.tell(at, code, table, found);
        match code.class() {
            class @ (class::KEY_COLUMN_UNKNOWN | class::COLUMN_REPEATED) => self.notes.add(class, &format!("{}.{found}", table.unwrap_or_default())),
            // The caller, who knows the line, adds the case of a table that is not known.
            class::TABLE_UNKNOWN => {}
            class => self.notes.count(class, 1),
        }
    }

    /// Tells a change, in the statement at byte `at` and on `line`, to a table the script has not made.
    pub(crate) fn tell_unknown_table(&mut self, at: usize, line: usize, written: &str) {
        self.tell(at, ProblemCode::TableUnknown, None, written);
        self.notes.add(class::TABLE_UNKNOWN, &format!("{line}: {written}"));
    }

    /// Takes the memory of a value of `fixed` bytes that holds `texts`.
    pub(crate) fn take(&mut self, fixed: usize, texts: &[&str]) -> Result<(), Error> {
        self.budget.take(texts.iter().fold(fixed, |sum, text| sum.saturating_add(text.len())))
    }

    /// Takes the memory of a list of `names`.
    pub(crate) fn take_names<'n>(&mut self, names: impl IntoIterator<Item = &'n String>) -> Result<(), Error> {
        names.into_iter().try_for_each(|name| self.take(NAME_BYTES, &[name]))
    }
}

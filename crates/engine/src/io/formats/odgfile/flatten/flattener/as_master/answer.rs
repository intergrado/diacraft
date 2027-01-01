//! How a section that a shape holds stands to the section of its master with the same number.

use crate::io::formats::odgfile::flatten::Work;
use diacraft_doc::{Cell, Cells, FormulaSlot, Section};

/// How a section a shape holds stands to its master's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Answer {
    /// It is the shape's own.
    Own,
    /// It is the master's, and each of its cells is as the file is to say it.
    Whole,
    /// It is the master's, and a cell of it has no value or is not there.
    Short,
}

impl Answer {
    /// The answer for two parts of one section.
    fn and(self, other: Answer) -> Answer {
        match (self, other) {
            (Answer::Own, _) | (_, Answer::Own) => Answer::Own,
            (Answer::Whole, Answer::Whole) => Answer::Whole,
            _ => Answer::Short,
        }
    }
}

/// How `own` stands to the master's section `theirs`: a step for each row and cell. With `itself` the two are one, and its own formulas are no cells of the shape's.
pub(super) fn judged(own: &Section, theirs: &Section, itself: bool, work: &mut Work) -> Result<Answer, String> {
    work.tick(u64::try_from(theirs.rows.len()).unwrap_or(u64::MAX))?;
    let marked = !own.raw.is_empty() || !own.passthrough.is_empty() || own.ext.get().is_some();
    if own.del || theirs.del || marked && !itself || own.rows.len() != theirs.rows.len() {
        return Ok(Answer::Own);
    }
    let mut answer = if itself { Answer::Short } else { cells(&own.cells, &theirs.cells, work)? };
    let mut last = None;
    for (row, master) in own.rows.iter().zip(theirs.rows.iter()) {
        // The rows are in the order of their numbers, each number once, so that merged with the master's they are the same rows.
        let numbered = row.ix.is_some() && row.ix > last && row.name.is_none() && !row.del;
        let marked = !row.raw.is_empty() || !row.passthrough.is_empty() || row.ext.get().is_some() || row.local_name.is_some();
        let alike = row.ix == master.ix && row.row_type == master.row_type && master.name.is_none() && !master.del;
        if answer == Answer::Own || !numbered || !alike || marked && !itself {
            return Ok(Answer::Own);
        }
        last = row.ix;
        if !itself {
            answer = answer.and(cells(&row.cells, &master.cells, work)?);
        }
    }
    Ok(answer)
}

/// How the cells `own` stand to the master's: a step for each.
fn cells(own: &Cells, theirs: &Cells, work: &mut Work) -> Result<Answer, String> {
    work.tick(u64::try_from(own.len().max(theirs.len())).unwrap_or(u64::MAX))?;
    if own.keys().any(|name| !theirs.contains_key(name)) {
        return Ok(Answer::Own);
    }
    Ok(theirs.iter().map(|(name, master)| cell(own.get(name), master)).fold(Answer::Whole, Answer::and))
}

/// How the cell `own` of a shape stands to the master's cell of its name.
pub(super) fn cell(own: Option<&Cell>, master: &Cell) -> Answer {
    let Some(own) = own else { return if says_nothing(master) { Answer::Whole } else { Answer::Short } };
    let inherits = own.formula == FormulaSlot::Inherit;
    // A resize works out an inherited cell anew and says no unit: it is the master's.
    let other_unit = own.unit != master.unit && !(inherits && own.unit.is_none());
    if own.error.is_some() || own.extra.is_some() || !own.raw.is_empty() || other_unit {
        return Answer::Own;
    }
    match (inherited(master), inherits) {
        (true, true) if own.value.is_some() => Answer::Whole,
        (true, true) => Answer::Short,
        (true, false) => Answer::Own,
        // The file gives the shape the master's constant, so a cell that inherits it is held as one.
        (false, true) if own.value.is_none() || own.value == master.value => Answer::Short,
        (false, false) if own.formula == master.formula && own.value == master.value && !says_nothing(master) => Answer::Whole,
        (false, _) => Answer::Own,
    }
}

/// Whether an instance inherits a formula with the master's cell.
pub(super) fn inherited(master: &Cell) -> bool {
    matches!(master.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit)
}

/// Whether the master's cell says nothing, so that an instance has none for it.
pub(in crate::io::formats::odgfile::flatten::flattener) fn says_nothing(master: &Cell) -> bool {
    master.formula == FormulaSlot::Absent && master.value.is_none()
}

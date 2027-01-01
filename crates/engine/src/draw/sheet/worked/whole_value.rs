//! The whole value of a cell a reader works out: the text a field shows is read with it, since it keeps the unit of a number, and a date is shown as a date.

use std::sync::Arc;

use diacraft_calc::Value as Calc;
use diacraft_calc::rules::MAX_TEXT_BYTES;
use diacraft_doc::{CellAddr, ShapeRef, SheetRef, Text};

use super::{Worked, count, keeps_text};

impl<'a> Worked<'a> {
    /// The text of the master `text` as the shape `at` that inherits it shows it, each field worked out as the picture draws it: what a command writes into a shape or a
    /// file when it gives the shape a text of its own.
    pub(crate) fn inherited_text(&self, at: &ShapeRef, text: &Arc<Text>) -> Arc<Text> {
        diacraft_calc::inherited_text_with(self.resolver(), at, text, MAX_TEXT_BYTES, &mut |sheet, addr| self.worked_value(sheet, addr))
    }

    /// The value the formula of the cell at `addr` of `sheet` works out to on that sheet, the unit of a number kept, where this reader works the cell out
    /// ([`Worked::needs_working_out`]); `None` where it is read as saved. A formula that gives a function the evaluator lacks, or no value, is `None` too, as the renderer reads it
    /// (`Cx::worked_value`). It is worked out once, within the budget, the give-up rules and the counts of [`Worked::answer`].
    pub(crate) fn worked_value(&self, sheet: &SheetRef, addr: &CellAddr) -> Option<Calc> {
        let found = self.resolver().resolve(sheet, addr)?;
        if !self.needs_working_out(sheet, addr, &found) {
            return None;
        }
        self.consulted.set(self.consulted.get().saturating_add(1));
        let key = (sheet.clone(), addr.clone());
        let mut state = self.state.borrow_mut();
        if let Some(known) = state.whole.get(&key) {
            count(|c| c.found = c.found.saturating_add(1));
            return known.clone();
        }
        if state.out {
            count(|c| c.unanswered = c.unanswered.saturating_add(1));
            return None;
        }
        let mut value = self.work_out(&mut state, &key).filter(|v| !matches!(v, Calc::Unsupported(_)));
        if let Some(Calc::Text(text)) = &value
            && !keeps_text(&mut state, text.len())
        {
            value = None;
        }
        state.whole.insert(key, value.clone());
        self.stop_when_full(&mut state);
        value
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/sheet/worked/whole_value/tests.rs"]
mod tests;

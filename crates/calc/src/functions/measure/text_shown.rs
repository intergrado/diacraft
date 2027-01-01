//! The text a shape shows, as a measure reads it: its own, or its master's with each field's value worked out on the shape where a reader of cells works it out.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, RowKey, ShapeRef, SheetRef, Text, TextPart};

use crate::eval::values::value::{CellError, Value};
use crate::eval::{CellAddress, Evaluator};
use crate::functions::field_text::inherited_text_charged;
use crate::rules::LOOP_ERROR;

impl Evaluator<'_, '_> {
    /// The text a shape shows: its own `Text`, or when it has none its master shape's, each field of that showing the shape's own row. A field whose value
    /// follows a call that answers for the shape shows the shape's own answer, as the picture does. `Err` for a text that can't be
    /// measured here.
    pub(super) fn text_to_measure(&mut self, at: &ShapeRef) -> Result<Option<Arc<Text>>, Value> {
        let Some(shape) = self.res.shape(at) else { return Err(Value::Error(CellError::Ref)) };
        if let Some(own) = &shape.text {
            return Ok(Some(Arc::clone(own)));
        }
        let Some(master) = (match self.res.master_step(at) {
            Ok(Some(step)) => self.res.shape(&step.shape).and_then(|m| m.text.clone()),
            _ => None,
        }) else {
            return Ok(None);
        };
        // A step for each field worked out, beside the steps the measure charges for the characters.
        let fields = master.parts.iter().filter(|p| matches!(p, TextPart::Fld { .. })).count().min(crate::MAX_INHERITED_FIELDS);
        if !self.steps(fields) {
            return Err(Value::Error(LOOP_ERROR));
        }
        let worked = self.worked_fields(at, &master);
        Ok(Some(inherited_text_charged(&self.res, &mut self.ctx, at, &master, &mut |_, addr| match &addr.row {
            Some(RowKey::Ix(ix)) => worked.get(ix).cloned(),
            _ => None,
        })))
    }

    /// The value of the `Value` cell of each field of `text` that the shape `at` works out, by the `IX` of its row; a field that is not here is read as saved. A value that reads this
    /// very measure ends in a loop, has no answer and is left out, so that the measure takes the saved text.
    fn worked_fields(&mut self, at: &ShapeRef, text: &Text) -> HashMap<u32, Value> {
        let sheet = SheetRef::Shape(at.clone());
        let mut asked = HashSet::new();
        let mut worked = HashMap::new();
        for part in &text.parts {
            let TextPart::Fld { ix, .. } = part else { continue };
            if asked.len() >= crate::MAX_INHERITED_FIELDS || !asked.insert(*ix) {
                continue;
            }
            let addr = CellAddr::in_row("Field", None, RowKey::Ix(*ix), "Value");
            let Some(found) = self.res.resolve(&sheet, &addr) else { continue };
            let cell = CellAddress::new(sheet.clone(), addr);
            if !self.needs_working_out(&cell, &found) {
                continue;
            }
            if let Some(value) = self.evaluate_worked_out(&cell).filter(|v| !matches!(v, Value::Unsupported(_))) {
                worked.insert(*ix, value);
            }
        }
        worked
    }
}

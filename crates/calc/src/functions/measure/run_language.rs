//! The language a run of a measured text is in.

use diacraft_doc::SheetRef;
use diacraft_doc::lang::{self, LineLetters};

use super::row_cell;
use crate::eval::Evaluator;
use crate::eval::values::value::Value;
use crate::rules::LOOP_ERROR;

impl Evaluator<'_, '_> {
    /// The language the run of `Character` row `ix` is measured in, as the text the layout reads (empty for no language), and the language its lines end by
    /// where that is another: found by the functions the renderer reads them by. The text of a cell is charged by its length before it is read, as a cell's
    /// `V` is, and what the format keeps is the tag of that language, at most [`lang::MAX_TAG_BYTES`] bytes, whatever the cell holds.
    pub(super) fn run_language(&mut self, sheet: &SheetRef, ix: u32, letters: &LineLetters) -> Result<(String, Option<&'static str>), Value> {
        if !self.steps(1) {
            return Err(Value::Error(LOOP_ERROR));
        }
        let (saved, stated) = lang::saved_value_stated(&self.res, sheet, &row_cell("Character", ix, "LangID"));
        if let Some(text) = saved
            && !self.work(text.len())
        {
            return Err(Value::Error(LOOP_ERROR));
        }
        let language = lang::shaping_tag(saved, self.document_language());
        let line_lang = letters.line_language(ix, stated, saved.map(|_| language.as_str()), self.document_language());
        Ok((language, line_lang))
    }
}

//! The run a paragraph with no letters would have: the row that words typed in an empty text are on.

use diacraft_fonts::script::FontSlot;

use super::{Numbering, State, full_cells, paragraph_layers, shape_base};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::shapes::Cx;

impl State<'_> {
    /// Makes row 0 of `Character` what a run with no letters reads in the one paragraph of a text with no characters. A paragraph that names no style gives none: the shape's own chain says it all.
    pub(in crate::read::elements::text) fn run_of_no_letters(&mut self, r: &mut Reader, cx: &mut Cx<'_>) -> Result<(), OdgError> {
        // A span that holds no character is no run, and what it was read on is no row of the text.
        self.characters = Numbering::default();
        let Some(style) = self.paras.first().and_then(|para| para.odf.style) else { return Ok(()) };
        let layers = paragraph_layers(r, cx, Some(style), self.shape_layers)?;
        let full = full_cells(r, cx, &layers, self.size, FontSlot::Latin)?.character;
        let base = shape_base(r, cx, self)?;
        self.characters.row(r, &base.character, full)?;
        Ok(())
    }
}

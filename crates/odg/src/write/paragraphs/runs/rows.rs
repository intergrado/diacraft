//! The rows of one section of a sheet by `IX`, and what each comes to once asked.

use crate::ext::hidden_runs;
use crate::write::paragraphs::runs::Props;
use crate::write::paragraphs::runs::Shares;
use crate::write::paragraphs::runs::row_props_with;
use crate::write::paragraphs::runs::slot_number;
use diacraft_doc::{Row, Sheet};
use diacraft_fonts::script::FontSlot;
use std::collections::HashMap;
use std::sync::Arc;

/// The rows of one section of a sheet by `IX`, and what each comes to once asked.
pub(crate) struct Rows<'a> {
    rows: HashMap<u32, &'a Row>,
    /// What each row comes to for each script type a run is in (a row with no `LangID` comes to the same for all three).
    done: HashMap<(u32, u8), Option<Arc<Props>>>,
    paragraph: bool,
    /// The colour an index of the fixed palette or the document's table names, as `#rrggbb`.
    palette: &'a dyn Fn(i64) -> Option<String>,
    /// A cell that holds a formula is taken as the value it was worked out to ([`Rows::of_values`]): its formula rides in DiaCraft's data on the shape's style.
    formulas_as_values: bool,
    /// The paragraph rows as said over the letters of a paragraph ([`Rows::props_over`]).
    shares: Shares,
}

impl<'a> Rows<'a> {
    /// The rows of the sheet's `Character` (or, for `paragraph`, `Paragraph`) sections, the first row of each `IX` standing for it.
    pub(crate) fn of(sheet: &'a Sheet, paragraph: bool, palette: &'a dyn Fn(i64) -> Option<String>, steps: &mut u64) -> Rows<'a> {
        let name = if paragraph { "Paragraph" } else { "Character" };
        let mut rows: HashMap<u32, &'a Row> = HashMap::new();
        for section in sheet.sections.iter().filter(|s| s.name.as_str() == name) {
            for row in section.rows.iter() {
                *steps = steps.saturating_add(1);
                if let Some(ix) = row.ix {
                    rows.entry(ix).or_insert(row);
                }
            }
        }
        Rows { rows, done: HashMap::new(), paragraph, palette, formulas_as_values: false, shares: Shares::default() }
    }

    /// [`Rows::of`], **a cell that holds a formula taken as the value it was worked out to** (a retext of a shape of the file whose run a family coloured by `RGB(38,38,38)`): the
    /// run's style says the value, as a new shape's does, and the formula rides in DiaCraft's data on the shape's style (`own::sheet_change` carries the rows that hold one).
    pub(crate) fn of_values(sheet: &'a Sheet, paragraph: bool, palette: &'a dyn Fn(i64) -> Option<String>, steps: &mut u64) -> Rows<'a> {
        Rows { formulas_as_values: true, ..Rows::of(sheet, paragraph, palette, steps) }
    }

    /// The row `ix` of the section, when the sheet has it.
    pub(crate) fn row(&self, ix: u32) -> Option<&'a Row> {
        self.rows.get(&hidden_runs::row_of(ix)).copied()
    }

    /// What row `ix` comes to for text of the Latin type, which is what a row that no run reads comes to (a paragraph's, a style sheet's): `None` for a row the sheet does not have or one with no
    /// cell, an error in words for a cell the writer cannot write.
    pub(crate) fn props(&mut self, ix: u32) -> Result<Option<Arc<Props>>, &'static str> {
        self.props_in(ix, FontSlot::Latin)
    }

    /// [`Rows::props`] of the paragraph row `ix` as it is said over the letters of the row `letters` ([`Shares::said`]).
    pub(crate) fn props_over(&mut self, ix: u32, letters: Option<&Row>) -> Result<Option<Arc<Props>>, &'static str> {
        Ok(self.props(ix)?.map(|props| self.shares.said(ix, props, letters)))
    }

    /// What row `ix` comes to for a run whose letters are mostly of the script type `slot`: a run's language is written into the triplet of that type.
    pub(crate) fn props_in(&mut self, ix: u32, slot: FontSlot) -> Result<Option<Arc<Props>>, &'static str> {
        let at = (ix, slot_number(slot));
        if let Some(done) = self.done.get(&at) {
            return Ok(done.clone());
        }
        let made = match self.rows.get(&hidden_runs::row_of(ix)) {
            Some(row) => row_props_with(row, self.paragraph, self.palette, Some(slot), self.formulas_as_values)?,
            None => None,
        };
        let made = hidden_runs::said(ix, made);
        self.done.insert(at, made.clone());
        Ok(made)
    }
}

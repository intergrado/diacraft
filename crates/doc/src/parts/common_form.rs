//! The formulas of a drawing in the form every program reads (`docs/commands/sheet.md`, "A cell of another page's own sheet" and what follows it).

use diacraft_formula::{Formula, common_form};

use crate::{Document, FormulaPages};

/// Puts formulas of one drawing in the form every program reads ([`common_form`]). It lists the names of the pages once, when a formula asks for one.
pub struct CommonForm<'d> {
    pages: FormulaPages<'d>,
}

impl<'d> CommonForm<'d> {
    /// For the formulas of `doc`.
    pub fn new(doc: &'d Document) -> CommonForm<'d> {
        CommonForm { pages: FormulaPages::new(doc) }
    }

    /// The formula `source` in the form every program reads; `None` when it is in that form already, and for a text that does not parse.
    pub fn of(&self, source: &str) -> Option<Formula> {
        common_form(source, &|name| self.pages.is_universal(name))
    }

    /// The pages of the drawing by the names a formula gives them.
    pub fn pages(&self) -> &FormulaPages<'d> {
        &self.pages
    }
}

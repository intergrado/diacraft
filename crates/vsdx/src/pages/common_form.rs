//! The formulas a VSDX file is written with, in the form every program reads (`docs/commands/sheet.md`, "A cell of another page's own sheet" and what follows it).
//!
//! The program that opens a VSDX file refuses some of what DiaCraft reads, and a cell that holds such a formula may be lost there: `Pages[Plan]!PageWidth` for
//! `Pages[Plan]!ThePage!PageWidth`, a page's name in quotes, a blank outside ASCII between two parts. **What the save writes has the form both read, and what a file holds stands**: a save
//! into a file leaves a formula the file holds as it is, and a new file (a drawing never saved, one read from another format, a Save As of another type) has every formula in that form.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CommonForm, Document, FormulaSlot, Lookup, Sheet, units_are_ours_to_state};
use diacraft_formula::may_need_common_form;
use diacraft_opc::Package;

use crate::pages::follow::own_formulas;
use crate::pages::written_cells::rewritten;
use crate::report::Variant;
use crate::write::WriteOptions;

/// The drawing `doc` with every formula in the form every program reads, for a file written from the model alone; `None` when each is so already. The engine asks for the same drawing before it
/// writes one from the model, so that the check after the save compares the file with the drawing it was written from.
///
/// **The unchanged drawing of another program keeps the formulas its file had** (a visit to a `.diacraft` file and back gives the file as it was), unless the file
/// is a new document.
pub fn in_common_form(doc: &Document, options: &WriteOptions) -> Option<Document> {
    let as_it_was_read = options.content_unchanged && !options.new_copy && !units_are_ours_to_state(doc);
    if as_it_was_read { None } else { written_so(doc, None) }
}

/// [`in_common_form`] for a save into the file `package`, which reads as `held`: a formula the file holds stands while the file keeps its type.
pub(crate) fn in_file(doc: &Document, held: &Document, package: &Package, asked: Option<Variant>) -> Option<Document> {
    let keeps_its_type = asked.is_none_or(|asked| package.parts().any(|part| package.content_type(part) == Some(asked.content_type())));
    written_so(doc, keeps_its_type.then_some(held))
}

fn written_so(doc: &Document, held: Option<&Document>) -> Option<Document> {
    let form = CommonForm::new(doc);
    rewritten(doc, held, &|sheet, held| cells_to_write(&form, sheet, held))
}

/// The cells of `sheet` whose formula is written in another form, with their addresses, leaving out a formula that `held` (the file's sheet of the same item) has in the same cell. A cell whose
/// value alone is new keeps the formula the file has.
fn cells_to_write(form: &CommonForm<'_>, sheet: &Sheet, held: Option<&Sheet>) -> Vec<(CellAddr, Cell)> {
    let stands =
        |addr: &CellAddr, cell: &Cell| held.is_some_and(|file| matches!(file.lookup(addr), Lookup::Found(filed) if filed.formula == cell.formula));
    own_formulas(sheet, may_need_common_form)
        .into_iter()
        .filter(|(addr, cell, _)| !stands(addr, cell))
        .filter_map(|(addr, cell, formula)| {
            let written = form.of(&formula.source)?;
            Some((addr, Cell { formula: FormulaSlot::Local(Arc::new(written)), ..cell.clone() }))
        })
        .collect()
}

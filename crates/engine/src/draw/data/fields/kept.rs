//! Which fields a refresh leaves with the text they have.

use std::sync::Arc;

use diacraft_doc::{FormulaSlot, Resolver, Row, Shape, ShapeRef, SheetRef, TextPart};

use super::row_addr;
use crate::draw::text_edit::master_text;

/// The functions whose answer is the time something was made or happened: a field that calls one shows the time of its own making where it already shows one, and it shows nothing
/// where the session knows no clock.
pub(crate) const CLOCK_CALLS: [&str; 5] = ["NOW", "DOCCREATION", "DOCLASTEDIT", "DOCLASTSAVE", "DOCLASTPRINT"];

/// Whether a function the evaluator cannot work out without a clock or a file stands in for a value that is not there (a field then shows nothing).
pub(super) fn lacks_input(name: &str) -> bool {
    CLOCK_CALLS.contains(&name)
}

/// The formula in force for the row's `Value` (its own, else the one it inherits), for a row that has one. A row that holds a value of its own with `F="Inh"` takes its formula
/// from further up, so the cell that holds the formula is asked, and not the cell that holds the value. A row with a value and no formula at all is a constant: its own cell holds
/// the formula in force, and that is none.
fn value_slot<'a>(res: &Resolver<'a>, at: &ShapeRef, ix: u32) -> Option<&'a FormulaSlot> {
    res.resolve(&SheetRef::Shape(at.clone()), &row_addr(ix, "Value")).and_then(|r| r.formula.cell).map(|cell| &cell.formula)
}

/// The formula in force for the row's `Value`, in upper case.
pub(super) fn value_formula(res: &Resolver<'_>, at: &ShapeRef, ix: u32) -> Option<String> {
    value_slot(res, at, ix).and_then(FormulaSlot::text).map(str::to_ascii_uppercase)
}

/// Whether the row's `Value` reads the file's name or its folder (`FILENAME`, `DIRECTORY`).
pub(super) fn reads_the_file(res: &Resolver<'_>, at: &ShapeRef, ix: u32) -> bool {
    value_formula(res, at, ix).is_some_and(|formula| formula.contains("FILENAME") || formula.contains("DIRECTORY"))
}

/// Whether the row's `Value` reads the page that shows the field: `PAGENUMBER` or `PAGENAME`. On a background page such a field shows the
/// page that uses the background, which the background page's own answer is not.
fn reads_the_page(res: &Resolver<'_>, at: &ShapeRef, ix: u32) -> bool {
    value_formula(res, at, ix).is_some_and(|formula| formula.contains("PAGENUMBER") || formula.contains("PAGENAME"))
}

/// Whether the row's `Value` reads the name of a page: `PAGENAME` or `BKGPAGENAME`.
fn reads_a_page_name(res: &Resolver<'_>, at: &ShapeRef, ix: u32) -> bool {
    value_formula(res, at, ix).is_some_and(|formula| formula.contains("PAGENAME"))
}

/// Whether a refresh leaves the text of the field `ix` as it is, for what the field reads and where it is:
///
/// * **A refresh for the name of a page** (`names_only`: a save that gave a page another name) leaves the text of every field whose own formula does not read a page's name and whose own `Value`
///   cell the commit did not change (`changed`) as it is: what a file holds is kept until `text.update_fields`.
/// * **A field on a background page** (`on_background`: a master page of an OpenDocument drawing) that reads the page shows the number or the name of the page that uses the background, so its text is left as
///   the file saved it: the background page's own answer (0 for a number) is not what it shows.
pub(super) fn keeps_its_text(res: &Resolver<'_>, at: &ShapeRef, ix: u32, names_only: bool, changed: bool, on_background: bool) -> bool {
    (names_only && !reads_a_page_name(res, at, ix) && !changed) || (on_background && reads_the_page(res, at, ix))
}

/// Whether the field `ix` of a shape that an edit made keeps the text it has: **it tells the time and already shows one of its own**, as a date inserted by hand does on
/// its copy. A field that shows none yet (a built-in master's `fld` holds no text, and a copy of a stencil's master holds no value of its own) is worked out.
///
/// What is its own: for a text the shape holds, a `fld` of the row with characters that are not those of its master's `fld` of the row (a stored date of the master is not the shape's); for
/// a text the master gives it (`inherited`), a `Value` in the shape's own row, which a refresh of the instance wrote.
pub(super) fn keeps_its_making(res: &Resolver<'_>, at: &ShapeRef, ix: u32, shape: &Shape, (inherited, own): (bool, Option<&Arc<Row>>)) -> bool {
    let tells_the_time = matches!(value_slot(res, at, ix), Some(FormulaSlot::Local(formula)) if formula.calls_any(&CLOCK_CALLS));
    if !tells_the_time {
        return false;
    }
    if inherited {
        return own.and_then(|row| row.cells.get("Value")).and_then(|cell| cell.value.as_ref()).is_some_and(|value| !value.text().is_empty());
    }
    let master: &[TextPart] = master_text(res, at).map_or(&[][..], |text| text.parts.as_slice());
    let of_master = |shown: &str| master.iter().any(|p| matches!(p, TextPart::Fld { ix: i, text } if *i == ix && text.as_ref() == shown));
    shape
        .text
        .iter()
        .flat_map(|text| text.parts.iter())
        .any(|p| matches!(p, TextPart::Fld { ix: i, text } if *i == ix && !text.is_empty() && !of_master(text)))
}

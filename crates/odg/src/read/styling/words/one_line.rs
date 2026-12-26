//! Whether a cell is one that the markup gives, and whether the width a person gave a text block keeps its words on one line.

use diacraft_doc::{Cell, FormulaSlot, Sheet};
use diacraft_formula::{Call, CellRef, Expr};

/// How many `MAX` in one another are looked through.
const MOST_DEPTH: usize = 8;

/// The widths that the markup of a shape gives a block over its whole frame.
const OVER_THE_FRAME: [&str; 3] = ["TEXTWIDTH(TheText)", "MAX(Width,TEXTWIDTH(TheText))", "MIN(Width,TEXTWIDTH(TheText))"];

/// Whether the cell is the one that the formula `given` makes, whatever its value on this machine; with none, whether there is no cell.
pub(crate) fn is_given(cell: Option<&Cell>, given: Option<&str>) -> bool {
    match (cell, given) {
        (None, None) => true,
        (Some(cell), Some(text)) => {
            matches!(cell.formula, FormulaSlot::Local(_)) && cell.formula.text() == Some(text) && cell.raw.is_empty() && cell.extra.is_none()
        }
        _ => false,
    }
}

/// Whether a text block of the width `width` keeps its words on one line: its formula calls `TEXTWIDTH(TheText)` with no second argument, alone or in a `MAX` (5).
pub(crate) fn keeps_on_one_line(width: Option<&Cell>) -> bool {
    let Some(FormulaSlot::Local(formula)) = width.map(|cell| &cell.formula) else { return false };
    formula.ast.as_ref().is_ok_and(|ast| is_wide(ast, MOST_DEPTH))
}

/// Whether the block of a sheet is one that the markup of a shape gives over its whole frame, whatever its values: the styles say it, and no text area does.
pub(crate) fn is_over_the_frame(sheet: &Sheet) -> bool {
    let formula = |name: &str| sheet.cell(name).map(|cell| cell.formula.text().unwrap_or_default());
    let is_one_of = |name: &str, texts: &[&str]| formula(name).is_none_or(|text| texts.contains(&text));
    formula("TxtWidth").is_some_and(|text| OVER_THE_FRAME.contains(&text))
        && is_one_of("TxtPinX", &["Width*0", "Width*1"])
        && is_one_of("TxtLocPinX", &["TxtWidth*0", "TxtWidth*1"])
        && ["TxtHeight", "TxtPinY", "TxtLocPinY"].into_iter().all(|name| sheet.cell(name).is_none())
}

/// Whether the value of `e` is no less than the width of the words set on one line.
fn is_wide(e: &Expr, depth: usize) -> bool {
    let Expr::Call(call) = e else { return false };
    if !call.qualifiers.is_empty() {
        return false;
    }
    if call.is("MAX") {
        return depth > 0 && call.args.iter().flatten().any(|arg| is_wide(arg, depth - 1));
    }
    is_width_of_the_words(call)
}

/// Whether the call is `TEXTWIDTH(TheText)`, the width of the words of the sheet itself set on one line.
pub(crate) fn is_width_of_the_words(call: &Call) -> bool {
    call.qualifiers.is_empty() && call.is("TEXTWIDTH") && matches!(call.args.as_slice(), [Some(Expr::Ref(of))] if is_the_text(of))
}

/// Whether the reference is `TheText`, the words of the sheet itself.
fn is_the_text(of: &CellRef) -> bool {
    of.qualifiers.is_empty() && matches!(of.path.as_slice(), [only] if only.index.is_none() && only.name.eq_ignore_ascii_case("TheText"))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/styling/words/one_line/tests.rs"]
mod tests;

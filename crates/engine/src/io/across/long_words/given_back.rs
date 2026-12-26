//! What a label holds of its text block once the wider one is taken off: what it held before its file was written, and what its master says is its master's again.

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Shape, Value, cell_info};

use super::formats::{is_in_the_middle, same};

/// The cells of a block that a VSDX file holds beside its width and its pins, as it holds every cell of a block (of `docs/commands/file.md`).
const BESIDE: [&str; 4] = ["TxtHeight", "TxtPinY", "TxtLocPinY", "TxtAngle"];

const PINS: [&str; 2] = ["TxtPinX", "TxtLocPinX"];

/// Whether the cell `name` of a text block, the width aside, says what a shape without it reads: its printed formula, or an angle of 0.
pub(super) fn says_nothing_new(shape: &Shape, name: &str) -> bool {
    let Some(cell) = shape.sheet.cell(name).filter(|_| BESIDE.contains(&name) || PINS.contains(&name)) else { return false };
    match (&cell.formula, cell_info(None, name).default_formula) {
        (FormulaSlot::Local(formula), Some(printed)) => same(formula, printed),
        (FormulaSlot::Absent, None) => number_in(cell) == Some(0.0),
        _ => false,
    }
}

/// `shape`, whose wider block is taken off, without the cells that only its file has a use for. `master` is the shape it is an instance of, and `was` how wide its own block is.
pub(super) fn given_back(mut shape: Shape, master: Option<&Shape>, was: f64) -> Shape {
    let has = |shape: &Shape, name: &str| shape.sheet.cell(name).is_some();
    let of_the_shape = !has(&shape, "TxtWidth");
    let of_the_master = master.filter(|master| has(master, "TxtWidth") || BESIDE.iter().chain(&PINS).any(|name| has(master, name)));
    if let Some(master) = of_the_master {
        if of_the_shape && !has(&shape, "TxtPinX") && says_nothing_new(master, "TxtPinX") {
            is_the_masters(&mut shape, master, "TxtPinX", was * 0.5);
        }
        is_the_masters(&mut shape, master, "TxtWidth", was);
        if master.sheet.cell("TxtLocPinX").and_then(|cell| cell.formula.text()).is_some_and(is_in_the_middle) {
            is_the_masters(&mut shape, master, "TxtLocPinX", was * 0.5);
        }
    } else if of_the_shape
        && BESIDE.iter().all(|name| says_nothing_new(&shape, name))
        && PINS.iter().all(|name| !has(&shape, name) || says_nothing_new(&shape, name))
    {
        let mut sheet = shape.counted_sheet();
        for name in BESIDE.iter().chain(&PINS) {
            sheet.remove_cell(&CellAddr::direct(name));
        }
    }
    shape
}

/// Leaves the cell `name` of `shape` to its master where it says what the master's does: with no cell where the master's value is `n` too, and else with the value alone.
fn is_the_masters(shape: &mut Shape, master: &Shape, name: &str, n: f64) {
    let Some(theirs) = master.sheet.cell(name) else { return };
    let cell = shape.sheet.cell(name);
    let says_the_same = cell.is_none_or(|cell| match (&cell.formula, &theirs.formula) {
        (FormulaSlot::Inherit, _) => true,
        (FormulaSlot::Local(own), FormulaSlot::Local(theirs)) => own.source == theirs.source,
        (FormulaSlot::Absent, FormulaSlot::Absent) => number_in(cell) == number_in(theirs),
        _ => false,
    });
    if !says_the_same {
        return;
    }
    let value = Value::number9(n);
    let unit = cell.unwrap_or(theirs).unit.clone();
    let mut sheet = shape.counted_sheet();
    if number_in(theirs) == value.number() {
        sheet.remove_cell(&CellAddr::direct(name));
    } else {
        // Refused only for a shape with as many cells as one may hold, which then reads its master's value.
        let _ = sheet.set_cell(&CellAddr::direct(name), Cell { unit, ..Cell::inherited(Some(value)) });
    }
}

fn number_in(cell: &Cell) -> Option<f64> {
    cell.value.as_ref().and_then(Value::number)
}

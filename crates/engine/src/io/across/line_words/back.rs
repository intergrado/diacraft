//! A connector of a file with the block that its drawing had.

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Shape, ShapeRef, SheetRef, Value};

use super::form::{SAME, constant, formula_of, is_a_size_of_ours, is_a_turn_of_ours, takes_the_line, turns_with_the_line};
use super::rows::{Was, is_nothing, take_off};
use crate::across::long_words::number_of;
use crate::draw::{Reader, wrapped};
use crate::stencil::number_text;

/// The cell of a size again, `None` for one that the connector takes from its master, and its number.
struct Size {
    cell: Option<Cell>,
    number: f64,
    /// Whether some sheet above the connector gives the size.
    is_inherited: bool,
}

/// `shape`, the connector at `at` of a file, with each cell of its block that a save changed as its drawing had it, and with no row that says so. A cell that somebody changed in another program stays,
/// and so do the sizes and the turn of a connector that another program gave a frame of its own.
pub(super) fn given_back(reader: &Reader<'_>, at: &ShapeRef, shape: &Shape, steps: &mut u64) -> Shape {
    let sheet = SheetRef::Shape(at.clone());
    let says = |name: &str| {
        reader.resolver().resolve(&sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell?.formula.text().map(str::to_owned))
    };
    let turns = says("Angle").is_some_and(|text| turns_with_the_line(&text));
    let mut number = |text: &str| number_of(reader.doc(), at, text, steps);
    let mut own = shape.clone();
    for (was, pin) in [(Was::Width, "TxtLocPinX"), (Was::Height, "TxtLocPinY")] {
        let Some(held) = was.of(shape) else { continue };
        // What the connector took from its master is read there again.
        let inherited = || {
            let found = reader.resolver().resolve_inherited(&sheet, &CellAddr::direct(was.cell()))?;
            let cell = found.formula.cell.or(found.value.cell)?;
            formula_of(cell).map(|formula| formula.source.as_ref().to_owned()).or_else(|| cell.value.as_ref().map(|value| value.text().to_owned()))
        };
        if let Some(size) = size_of(shape, was, held, turns, inherited, &mut number) {
            put_size(&mut own, was, pin, size);
        }
    }
    if let Some(held) = Was::Turn.of(shape).filter(|_| turns) {
        put_turn(&mut own, held);
    }
    take_off(&mut own);
    own
}

/// The size `was` that the drawing had, by the row `held`. `None` where the file's stays.
fn size_of(
    shape: &Shape,
    was: Was,
    held: &Cell,
    turns: bool,
    inherited: impl Fn() -> Option<String>,
    number: &mut dyn FnMut(&str) -> Option<f64>,
) -> Option<Size> {
    let now = shape.sheet.cell(was.cell())?;
    let written = held.value.as_ref().and_then(Value::number);
    if !is_a_size_of_ours(now, written) {
        return None;
    }
    if let Some(formula) = formula_of(held) {
        let needs_the_turn = takes_the_line(&formula.source)?;
        if needs_the_turn && !turns {
            return None;
        }
        let size = number(&formula.source)?;
        let is_as_it_was = written.is_some_and(|written| (written - size).abs() <= SAME);
        let value = if is_as_it_was { held.value.clone() } else { Value::from_number(size) };
        return Some(Size { cell: Some(Cell { value, ..held.clone() }), number: size, is_inherited: false });
    }
    let above = inherited();
    let text = above.as_deref().unwrap_or(if was == Was::Width { "Width*1" } else { "Height*1" });
    if takes_the_line(text) == Some(true) && !turns {
        return None;
    }
    Some(Size { cell: None, number: number(text)?, is_inherited: above.is_some() })
}

fn put_size(own: &mut Shape, was: Was, pin: &str, size: Size) {
    let mut sheet = own.counted_sheet();
    let addr = CellAddr::direct(was.cell());
    // (Each cell is there to be changed, so none is refused for room.)
    match size.cell {
        Some(cell) => drop(sheet.set_cell(&addr, cell)),
        None if size.is_inherited => drop(sheet.set_cell(&addr, Cell::inherited(Value::from_number(size.number)).with_unit("IN"))),
        None => drop(sheet.remove_cell(&addr)),
    }
    let addr = CellAddr::direct(pin);
    if let Some(cell) = sheet.sheet.cell(pin).filter(|cell| constant(cell).is_none()).cloned() {
        drop(sheet.set_cell(&addr, Cell { value: Value::from_number(size.number / 2.0), ..cell }));
    }
}

/// Makes the turn of the words the number it is, or takes the cell away where the drawing had none.
fn put_turn(own: &mut Shape, held: &Cell) {
    let addr = CellAddr::direct(Was::Turn.cell());
    let Some(now) = own.sheet.cell(Was::Turn.cell()).filter(|cell| is_a_turn_of_ours(cell)).cloned() else { return };
    let mut sheet = own.counted_sheet();
    if is_nothing(held) {
        sheet.remove_cell(&addr);
        return;
    }
    let Some(angle) = now.value.as_ref().and_then(Value::number) else { return };
    let is_as_it_was = constant(held).is_some_and(|was| wrapped(was - angle).abs() <= SAME);
    let cell =
        if is_as_it_was { held.clone() } else { Cell { formula: FormulaSlot::Absent, value: Some(Value::from_text(&number_text(angle))), ..now } };
    drop(sheet.set_cell(&addr, cell));
}

//! The masters that are as large on paper on every page: their size, and every fixed length of their figure, is a length on paper times the page's scale.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Shape, Value};

use super::page_sides::PageSides;
use super::{MM_PER_INCH, of};
use crate::stencil::build::put_cell;
use crate::stencil::group_master::{Factor, drop_factor};
use crate::stencil::meta::Units;
use crate::stencil::{MasterSpec, number_text};

/// How long a length of one on paper is on the page a shape stands on, in its drawing units.
const BY_THE_PAGE: &str = "ThePage!DrawingScale/ThePage!PageScale";

/// The finest a metric size is given to, in millimetres.
const FINEST: f64 = 1.0e-6;

/// What a formula that follows the factor of a drop reads.
const FACTOR: &str = "DropOnPageScale";

/// What a side reads that the master works out from the parts it holds, the cells of a House of Quality: the parts are lengths on paper themselves.
const WORKED: &str = "User.";

/// `shape`, the own shape of `spec`'s master for a page of `units`, with each of `Width` and `Height` that the table says is a length on paper as a formula over the page's scale: the size
/// the master holds, times `ThePage!DrawingScale/ThePage!PageScale`. A side that the master works out from its parts keeps its formula. As it is for every other master.
pub(crate) fn sized_on_paper(spec: &MasterSpec, units: Units, mut shape: Shape) -> Shape {
    let Some(found) = of(spec, units).filter(|found| found.scale.follows_page != PageSides::Neither) else { return shape };
    lengths_by_the_page(&mut shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for name in ["Width", "Height"].into_iter().filter(|name| found.scale.follows_page.holds(name)) {
        if sheet.cell(name).is_some_and(|cell| matches!(&cell.formula, FormulaSlot::Local(formula) if formula.source.contains(WORKED))) {
            continue;
        }
        let Some((size, unit)) = sheet.cell(name).and_then(|cell| Some((cell.value.as_ref()?.number()?, cell.unit.clone()))) else { continue };
        // A metric size is no whole number of inches, which the cell may hold to nine places: it is written in millimetres, as it was given.
        let (length, inches) = match found.units {
            Units::Metric => {
                let millimetres = (size * MM_PER_INCH / FINEST).round() * FINEST;
                (format!("{} mm", number_text(millimetres)), millimetres / MM_PER_INCH)
            }
            Units::Us => (format!("{} in", number_text(size)), size),
        };
        let sized = Cell::with_formula(&format!("{length}*{BY_THE_PAGE}"), Value::from_number(inches));
        put_cell(sheet, &CellAddr::direct(name), Cell { unit, ..sized });
    }
    shape
}

/// Writes the page's scale in the place of the factor of a drop, which is 1 on a page within the range of eight, in every formula of `shape` and its members: a handle that keeps its distance
/// from the box and a radius are lengths on paper as the box is. On the master's own page, which has no scale, each is what it was.
fn lengths_by_the_page(shape: &mut Shape) {
    let follow = |cell: &mut Cell| {
        let FormulaSlot::Local(formula) = &cell.formula else { return };
        if formula.source.contains(FACTOR) {
            let by_the_page = format!("({BY_THE_PAGE})");
            let text = formula.source.replace(drop_factor(Factor::Shape), &by_the_page).replace(drop_factor(Factor::Group), &by_the_page);
            cell.formula = Cell::with_formula(&text, None).formula;
        }
    };
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.values_mut().for_each(follow);
    for section in sheet.sections.iter_mut() {
        let section = Arc::make_mut(section);
        section.cells.values_mut().for_each(follow);
        for row in section.rows.iter_mut() {
            Arc::make_mut(row).cells.values_mut().for_each(follow);
        }
    }
    for at in 0..shape.children.len() {
        if let Some(member) = shape.children.get_mut(at) {
            lengths_by_the_page(Arc::make_mut(member));
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/model/scale/on_paper/tests.rs"]
mod tests;

//! Writes `Rounding` 0 on the parts of a built-in figure that meet, so that a theme with round corners leaves no gap between them (`docs/commands/themes.md`). A `Rounding` that a shape
//! holds already stays.

use diacraft_doc::{CellAddr, Document, Owner, ShapeRef, SheetRef};

use super::{Figures, MasterShape, master_shape};
use crate::draw::Problem;
use crate::stencil::length;

/// Squares the parts of master `master` that follow the `Theme` style and meet another part. → whether a cell was written.
pub(in crate::theme) fn square_master(doc: &mut Document, master: u32, figures: &mut Figures) -> Result<bool, Problem> {
    let theme = figures.theme();
    let rounded = |path: &&Vec<u32>| {
        master_shape(doc, &MasterShape { master, path: (*path).clone() })
            .is_some_and(|shape| shape.sheet.links.line == Some(theme) && shape.sheet.cell("Rounding").is_none())
    };
    let places: Vec<Vec<u32>> = figures.of(doc, master).through_master.iter().filter(rounded).cloned().collect();
    for path in &places {
        write_zero(doc, ShapeRef { owner: Owner::Master(master), path: path.clone() })?;
    }
    Ok(!places.is_empty())
}

/// Whether the shape of a master at `at` meets another part of its figure, so that an instance of it that links the `Theme` style itself is to hold a 0.
pub(in crate::theme) fn meets_another(doc: &Document, at: &MasterShape, figures: &mut Figures) -> bool {
    figures.of(doc, at.master).by_instance.contains(&at.path)
}

/// Squares the shape at `path` of page `page`, which links the `Theme` style itself and stands for the shape `at` of a master, where that is a part that meets another. → whether the cell was written.
pub(in crate::theme) fn square_instance(
    doc: &mut Document,
    page: u32,
    path: &[u32],
    at: &MasterShape,
    figures: &mut Figures,
) -> Result<bool, Problem> {
    let place = ShapeRef { owner: Owner::Page(page), path: path.to_vec() };
    let rounded = doc.shape(&place).is_some_and(|shape| shape.sheet.links.line == Some(figures.theme()) && shape.sheet.cell("Rounding").is_none());
    if !rounded || !meets_another(doc, at, figures) {
        return Ok(false);
    }
    write_zero(doc, place)?;
    Ok(true)
}

/// Writes `Rounding` 0 on the shape at `place`, in the unit that its width shows.
fn write_zero(doc: &mut Document, place: ShapeRef) -> Result<(), Problem> {
    let mut zero = length(0.0);
    if let Some(unit) = doc.shape(&place).and_then(|shape| shape.sheet.cell("Width")).and_then(|cell| cell.unit.clone()) {
        zero.unit = Some(unit);
    }
    let mut sheet = doc.counted_mut(&SheetRef::Shape(place)).ok_or_else(|| Problem::failed("a shape that the theme reaches is not there"))?;
    sheet.set_cell(&CellAddr::direct("Rounding"), zero)?;
    Ok(())
}

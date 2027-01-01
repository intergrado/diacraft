//! Keeps the shades of a built-in figure plain (`docs/commands/themes.md`): a member whose fill is a shade of its group's follows the `Theme` style for the rest of its fill, and a
//! style of gradients would draw the theme's own gradient over the shade. So where the member begins to follow it, a `FillGradientEnabled` of 0 is written, on the master's shape
//! writes a `Rounding`. A `FillGradientEnabled` that a shape holds already stays.

use diacraft_doc::{Cell, CellAddr, Document, Owner, Shape, ShapeRef, SheetRef, Value};

use super::{Figures, MasterShape, master_shape};
use crate::draw::Problem;

/// The cell that says whether a fill is a gradient.
const GRADIENT: &str = "FillGradientEnabled";

/// Keeps the shades of master `master` that follow the `Theme` style `theme` plain. → whether a cell was written.
pub(in crate::theme) fn plain_shades(doc: &mut Document, master: u32, figures: &mut Figures) -> Result<bool, Problem> {
    let theme = figures.theme();
    let open =
        |path: &&Vec<u32>| master_shape(doc, &MasterShape { master, path: (*path).clone() }).is_some_and(|shape| takes_a_gradient(shape, theme));
    let places: Vec<Vec<u32>> = figures.of(doc, master).shades.iter().filter(open).cloned().collect();
    for path in &places {
        write_plain(doc, ShapeRef { owner: Owner::Master(master), path: path.clone() })?;
    }
    Ok(!places.is_empty())
}

/// Keeps the shape at `path` of page `page` plain where it links the `Theme` style itself, whose cells it reads before its master's, and stands for the shape `at` of a master that is a shade.
pub(in crate::theme) fn plain_shade_of_instance(
    doc: &mut Document,
    page: u32,
    path: &[u32],
    at: &MasterShape,
    figures: &mut Figures,
) -> Result<(), Problem> {
    let place = ShapeRef { owner: Owner::Page(page), path: path.to_vec() };
    let open = doc.shape(&place).is_some_and(|shape| takes_a_gradient(shape, figures.theme()));
    if open && figures.of(doc, at.master).shades.contains(&at.path) { write_plain(doc, place) } else { Ok(()) }
}

/// Whether the shape reads the gradient of the style `theme`, which it links itself.
fn takes_a_gradient(shape: &Shape, theme: u32) -> bool {
    shape.sheet.links.fill == Some(theme) && shape.sheet.cell(GRADIENT).is_none()
}

fn write_plain(doc: &mut Document, place: ShapeRef) -> Result<(), Problem> {
    let mut sheet = doc.counted_mut(&SheetRef::Shape(place)).ok_or_else(|| Problem::failed("a shape that the theme reaches is not there"))?;
    sheet.set_cell(&CellAddr::direct(GRADIENT), Cell::constant(Value::from_text("0")))?;
    Ok(())
}

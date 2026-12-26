//! The toggle of the `FlipY` of a one-dimensional shape that is flipped (**FLIP-1D-1**), so that what stands on one side of its line
//! goes over to the other.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, ShapeRef, ShapeType, Value};

use super::{Kind, Target, Write, glued_ends};
use crate::draw::connector_split::is_connector;
use crate::draw::dimension::is_dimension;
use crate::draw::read::Reader;
use crate::draw::{Problem, shape_mut};

/// Plans the toggle of the `FlipY` of a flipped one-dimensional shape: a drawn line, a file's line and an arrow of a stencil alike. None for a connector, which is
/// routed again, for a dimension, for a guide or another program's object, for a shape both of whose ends are glued, and for a `FlipY` under `GUARD`. A toggle that
/// gives what the shape's master gives is not written: the shape is named in `restored`, whose own `FlipY` [`restore`] takes away, so that two flips give the cells back.
pub(super) fn plan(doc: &Document, page: u32, reader: &Reader<'_>, t: &Target, writes: &mut Vec<Write>, restored: &mut Vec<ShapeRef>) {
    if glued_ends(doc, page, t.id) == (true, true) || !turns_over(reader, t) {
        return;
    }
    let addr = CellAddr::direct("FlipY");
    let found = reader.resolver().resolve(&t.sheet, &addr);
    if found.is_some_and(|f| f.formula.cell.is_some_and(Cell::is_guarded)) {
        return;
    }
    let flipped = !reader.pose(&t.sheet).flip_y;
    if as_the_master_gives(reader, t, &addr, flipped) {
        restored.push(t.at.clone());
    } else {
        writes.push(Write { sheet: t.sheet.clone(), name: "FlipY", kind: Kind::Flag, value: if flipped { 1.0 } else { 0.0 } });
    }
}

/// Takes away the own `FlipY` of each shape [`plan`] named, so that it reads its master's again.
pub(super) fn restore(doc: &mut Document, page: u32, shapes: &[ShapeRef]) -> Result<(), Problem> {
    for at in shapes {
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        Arc::make_mut(&mut shape.sheet).remove_cell(&CellAddr::direct("FlipY"));
    }
    Ok(())
}

/// Whether a flip toggles the `FlipY` of a one-dimensional shape: a shape or a group that is no connector and no dimension.
fn turns_over(reader: &Reader<'_>, t: &Target) -> bool {
    reader.doc().shape(&t.at).is_some_and(|shape| matches!(shape.kind, ShapeType::Shape | ShapeType::Group | ShapeType::Unspecified))
        && !is_connector(reader, &t.sheet)
        && !is_dimension(reader, &t.at, &t.sheet)
}

/// Whether `flipped` is what the shape reads with no `FlipY` of its own, from its master (none means not flipped), so that its own cell can go. A shape with no master
/// keeps its cell, and so does one whose master gives `FlipY` by a formula.
fn as_the_master_gives(reader: &Reader<'_>, t: &Target, addr: &CellAddr, flipped: bool) -> bool {
    if !reader.doc().shape(&t.at).is_some_and(|shape| shape.master.is_some() || shape.master_shape.is_some()) {
        return false;
    }
    let resolver = reader.resolver();
    let cell = resolver.inherits(&t.sheet, addr).then(|| resolver.resolve_inherited(&t.sheet, addr)).flatten();
    if cell.as_ref().is_some_and(|f| f.formula.cell.is_some_and(|c| c.formula.text().is_some())) {
        return false;
    }
    let given = cell.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number));
    given.is_some_and(|n| n != 0.0) == flipped
}

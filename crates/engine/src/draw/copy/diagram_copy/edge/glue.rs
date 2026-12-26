//! What holds the two ends of a one-dimensional shape: its `Connect` rows of ends, and the ends that holds on lines. A row of a control handle is of no end, and the
//! file has no place for it.

use diacraft_doc::{CellAddr, Connect, Shape, SheetRef};

use super::super::shape::{Mapper, Node};
use super::formula_at;
use crate::draw::line_glue;

/// The `Connect` rows of the ends of the shape `id` of `node`, none when `node.left_out` is not empty. A master's member that an instance leaves out has no `Connect` rows of its
/// own. A row of a control handle is none.
pub(super) fn glue_rows(mapper: &Mapper<'_, '_>, node: &Node, id: u32) -> Vec<Connect> {
    rows_of(mapper, node, id).iter().filter(|connect| of_an_end(connect)).cloned().collect()
}

/// All the `Connect` rows of the shape `id` of `node`, of its ends and of its control handles.
fn rows_of<'m>(mapper: &'m Mapper<'_, '_>, node: &Node, id: u32) -> &'m [Connect] {
    if node.left_out.is_empty() { mapper.glue.get(&id).map(Vec::as_slice).unwrap_or_default() } else { &[] }
}

/// Whether a `Connect` row is of an end of its shape, and not of a control handle.
fn of_an_end(connect: &Connect) -> bool {
    connect.from_cell.as_deref().is_none_or(|c| c.starts_with("Begin") || c.starts_with("End"))
}

/// Counts each glued control handle of the shape of `node`: the file has no place for a handle's glue.
pub(in crate::draw::copy::diagram_copy) fn count_control_glue(mapper: &mut Mapper<'_, '_>, node: &Node, shape: &Shape) {
    let handles = rows_of(mapper, node, shape.id).iter().filter(|connect| !of_an_end(connect)).count();
    for _ in 0..handles {
        mapper.count("drawio_write_glue_dropped", shape);
    }
}

/// Whether neither end of the one-dimensional shape of `node` of `sheet` is glued, to a shape or onto a line.
pub(in crate::draw::copy::diagram_copy) fn ends_are_free(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef, shape: &Shape) -> bool {
    let rows = glue_rows(mapper, node, shape.id);
    rows.is_empty() && held_ends(mapper, sheet, &rows).is_empty()
}

/// Whether a `Connect` row is of the begin.
pub(super) fn of_begin(connect: &Connect) -> bool {
    connect.from_cell.as_deref().is_some_and(|c| c.starts_with("Begin"))
}

/// The cells of an end.
pub(super) fn end_cells(begin: bool) -> (&'static str, &'static str) {
    if begin { ("BeginX", "BeginY") } else { ("EndX", "EndY") }
}

/// The ends of the one-dimensional shape of `sheet` that holds on a line, which no `Connect` row of `glue` says: whether each is the begin, and the line's `ID`.
pub(super) fn held_ends(mapper: &Mapper<'_, '_>, sheet: &SheetRef, glue: &[Connect]) -> Vec<(bool, u32)> {
    [true, false]
        .into_iter()
        .filter(|begin| !glue.iter().any(|connect| of_begin(connect) == *begin))
        .filter_map(|begin| {
            let (x, y) = end_cells(begin);
            let (x, y) = (formula_at(mapper, sheet, &CellAddr::direct(x))?, formula_at(mapper, sheet, &CellAddr::direct(y))?);
            Some((begin, line_glue::held_on(&x, &y)?))
        })
        .collect()
}

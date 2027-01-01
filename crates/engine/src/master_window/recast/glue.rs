//! The connectors glued to the connection points of one shape, made to name another: a shape that became a member of a group, or a member that became the shape, has another `ID` and the same points.

use std::collections::HashSet;

use diacraft_doc::{Cell, CellAddr, Connect, Connects, Document, FormulaSlot};

use crate::draw::{Problem, page_index, page_mut, shape_mut};

/// The number a connection point's part starts at.
const FIRST_POINT: u32 = 100;

/// Makes the ends of connectors of `page` that are glued to a point of `from` name `to`: their rows of `Connect`, and in their formulas what names a cell of `from`. With `every` each name
/// of `from` in those connectors goes over, what triggers on it too, since `from` is there no more.
pub(super) fn move_point_glue(doc: &mut Document, page: u32, from: u32, to: u32, every: bool) -> Result<(), Problem> {
    let Some(connects) = doc.page(page).map(|p| p.connects.clone()) else { return Ok(()) };
    let glued: HashSet<u32> = connects.iter().filter(|c| is_point(c, from)).map(|c| c.from_sheet).collect();
    if glued.is_empty() {
        return Ok(());
    }
    let (old, new) = if every {
        (format!("Sheet.{from}!"), format!("Sheet.{to}!"))
    } else {
        (format!("Sheet.{from}!Connections."), format!("Sheet.{to}!Connections."))
    };
    for connector in &glued {
        rename(doc, page, *connector, &old, &new)?;
    }
    let moved: Vec<Connect> = connects
        .iter()
        .map(|c| {
            let mut c = c.clone();
            if is_point(&c, from) {
                c.to_sheet = to;
            }
            c
        })
        .collect();
    let held = page_mut(doc, page).ok_or_else(|| Problem::failed("a page went away"))?;
    held.connects = Connects::from_vec(moved);
    Ok(())
}

fn is_point(connect: &Connect, to: u32) -> bool {
    connect.to_sheet == to && connect.to_part.is_some_and(|part| part >= FIRST_POINT)
}

/// Writes `new` for `old` in the formulas of the shape `id` of `page`.
fn rename(doc: &mut Document, page: u32, id: u32, old: &str, new: &str) -> Result<(), Problem> {
    let Some(at) = page_index::find_shape(doc, page, id) else { return Ok(()) };
    let Some(shape) = doc.shape(&at) else { return Ok(()) };
    let renamed: Vec<(CellAddr, Cell)> = shape
        .sheet
        .cells
        .iter()
        .filter_map(|(name, cell)| {
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            let source = formula.source.contains(old).then(|| formula.source.replace(old, new))?;
            let mut now = Cell::with_formula(&source, cell.value.clone());
            now.unit = cell.unit.clone();
            Some((CellAddr::direct(name.as_str()), now))
        })
        .collect();
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("a shape went away"))?;
    for (addr, cell) in renamed {
        shape.counted_sheet().set_cell(&addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
    }
    Ok(())
}

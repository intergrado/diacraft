//! What a move, a drop or a paste leaves on the items that changed lists, before the lists are laid out: a new row takes its list's turn, and an item that left takes its master's
//! width again, as the list's layout wrote over it.

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, ShapeRef, SheetRef, Source};

use super::{Arrived, Lens, row, turn_joined, work_out, work_out_ties};
use crate::draw::container::page::{Unique, Work};
use crate::draw::drop_scale::{Scaling, SheetScale, size_cells};
use crate::draw::worked::Worked;
use crate::draw::{Problem, page_index, shape_mut};

/// Turns the rows that joined a list as it is turned, and gives the items that left one their master's width.
pub(in crate::draw::container) fn settle_arrivals(doc: &mut Document, page: u32, arrived: &Arrived) -> Result<(), Problem> {
    for (list, joined) in &arrived.joined {
        turn_joined(doc, page, *list, joined)?;
    }
    restore_widths(doc, page, &arrived.left)
}

/// Gives each item of `left`, taken out of a classifier by a move, its master's width again, around its pin: the width the layout wrote over it goes, so that it inherits
/// the master's and its local pin and text follow. **What is not the layout's stays**: a width the item holds as a formula (the person's own, a `GUARD` among them, which the layout keeps too) and the
/// width of a shape with no master to take one from. An item dropped beyond the range of its drawing scale (`DropOnPageScale`) takes the master's width times that factor, as its drop did.
fn restore_widths(doc: &mut Document, page: u32, left: &[(u32, u32)]) -> Result<(), Problem> {
    let ids: Vec<u32> = left.iter().map(|(item, _)| *item).collect();
    // An item that holds `User.ItemIndex` reads its place from its ties (`LISTORDER()`, -1 out of any list), and an entity's attribute its height from that: the ties the move
    // wrote are worked out first.
    let placed: Vec<u32> = {
        let worked = Worked::new(doc);
        let addr = row("ItemIndex");
        ids.iter()
            .copied()
            .filter(|id| {
                page_index::find_shape(doc, page, *id)
                    .is_some_and(|at| worked.resolver().resolve(&SheetRef::Shape(at), &addr).is_some_and(|found| found.formula.cell.is_some()))
            })
            .collect()
    };
    work_out_ties(doc, page, placed)?;
    // What each item takes: `None` inherits the master's width, `Some` is the master's at the item's drop factor.
    let mut takes: Vec<(u32, ShapeRef, Option<Cell>)> = Vec::new();
    {
        let worked = Worked::new(doc);
        let lens = Lens::new(doc, page);
        let addr = CellAddr::direct("Width");
        for (id, list) in left {
            // An item turned or flipped against its list keeps its own width in it, so it keeps it out of one. One turned as its list was laid out in the list's frame.
            if lens.turned(*id) && !lens.turned_as(*list, *id) {
                continue;
            }
            let Some(at) = page_index::find_shape(doc, page, *id) else { continue };
            let Some(own) = doc.shape(&at).and_then(|shape| shape.sheet.cell("Width")) else { continue };
            if matches!(own.formula, FormulaSlot::Local(_)) {
                continue;
            }
            let Ok(Some(step)) = worked.resolver().master_step(&at) else { continue };
            let master = SheetRef::Shape(step.shape);
            if worked.resolver().resolve(&master, &addr).is_none_or(|found| found.formula.source == Source::Default) {
                continue;
            }
            // How many times the size of its master the item is: what it reads over what the master's shape holds.
            let held = |sheet: &SheetRef| worked.number_named(sheet, "DropOnPageScale").filter(|f| f.is_finite() && *f > 0.0);
            let factor = held(&SheetRef::Shape(at.clone())).map(|own| own / held(&master).unwrap_or(1.0));
            let scaled = factor
                .and_then(|factor| size_cells(&worked, &master, &Scaling::of(SheetScale::factor(factor), SheetScale::NONE), false))
                .and_then(|cells| cells.into_iter().find(|(name, _)| *name == "Width").and_then(|(_, cell)| cell));
            takes.push((*id, at, scaled));
        }
    }
    if takes.is_empty() {
        return Ok(());
    }
    // Working the cells out reads the page once, as the layout's writes do: charged to the edit's budget.
    Work::new().charge(16 + doc.page(page).map_or(0, |p| p.shapes.len()) / 64)?;
    let before = doc.clone();
    let mut changed: Vec<(SheetRef, CellAddr)> = Vec::with_capacity(takes.len());
    let mut touched = Unique::new();
    for (id, at, value) in takes {
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed(format!("shape {id} went away")))?;
        let mut sheet = shape.counted_sheet();
        let addr = CellAddr::direct("Width");
        match value {
            Some(cell) => {
                sheet.set_cell(&addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
            }
            None => {
                sheet.remove_cell(&addr);
            }
        }
        changed.push((SheetRef::Shape(at), addr));
        touched.push(id);
    }
    work_out(doc, &before, page, changed, touched.into_vec())
}

//! The glue a flip lets go of. A connector or a line that is glued to a shape the flip does not take along is freed before it is mirrored: each glued end
//! is written as a plain number where it is, and its `Connect` rows go. A line whose glued shapes are all flipped with it stays glued and follows them.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Cell, CellAddr, CellEdit, Connects, Document, Value};

use super::Target;
use crate::draw::hand::HAND_EDITED;
use crate::draw::read::Reader;
use crate::draw::shapes::{end_cells, subtree_ids};
use crate::draw::{Problem, checked, page_mut, write_cells};
use crate::stencil;

/// The lines among `taken` (the shapes a flip takes) that let go of their glue: each is glued to a shape that is neither one of them nor inside one of them.
pub(super) fn loose<'a>(doc: &Document, page: u32, taken: &'a [Target]) -> Vec<&'a Target> {
    let Some(p) = doc.page(page) else { return Vec::new() };
    let flipped: HashSet<u32> = taken.iter().filter_map(|t| doc.shape(&t.at)).flat_map(|shape| subtree_ids(shape)).collect();
    let lines: HashSet<u32> = taken.iter().filter(|t| t.one_d).map(|t| t.id).collect();
    let loose: HashSet<u32> = p
        .connects
        .iter()
        .filter(|c| lines.contains(&c.from_sheet) && end_cells(c.from_cell.as_deref()).is_some() && !flipped.contains(&c.to_sheet))
        .map(|c| c.from_sheet)
        .collect();
    taken.iter().filter(|t| t.one_d && loose.contains(&t.id)).collect()
}

/// Lets go of the glue of the ends of `lines`, all in one pass: the glued ends become plain numbers where they are, a hand edit of a route is undone (the route is
/// made again from the new ends), and the `Connect` rows of the ends go.
pub(super) fn release(doc: &mut Document, page: u32, lines: &[&Target]) -> Result<(), Problem> {
    if lines.is_empty() {
        return Ok(());
    }
    let ids: HashSet<u32> = lines.iter().map(|t| t.id).collect();
    let mut glued: HashMap<u32, Vec<(&'static str, &'static str)>> = HashMap::new();
    for row in doc.page(page).into_iter().flat_map(|p| p.connects.iter()).filter(|c| ids.contains(&c.from_sheet)) {
        let Some(cells) = end_cells(row.from_cell.as_deref()) else { continue };
        let ends = glued.entry(row.from_sheet).or_default();
        if !ends.contains(&cells) {
            ends.push(cells);
        }
    }
    let writes = {
        let reader = Reader::new(doc);
        let mut writes = Vec::new();
        for t in lines {
            for (x_cell, y_cell) in glued.get(&t.id).into_iter().flatten() {
                for name in [*x_cell, *y_cell] {
                    let value = checked(name, reader.number(&t.sheet, name))?;
                    let cell = Cell::constant(Value::from_text(&stencil::number_text(value))).with_unit("IN");
                    writes.push((t.sheet.clone(), CellAddr::direct(name), CellEdit::Cell(cell)));
                }
            }
            if (reader.number(&t.sheet, "ConFixedCode") - HAND_EDITED).abs() < 0.5 {
                writes.push((t.sheet.clone(), CellAddr::direct("ConFixedCode"), CellEdit::Value(Value::from_text("0"))));
            }
        }
        writes
    };
    write_cells(doc, writes)?;
    let p = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    let kept = p.connects.iter().filter(|c| !ids.contains(&c.from_sheet) || end_cells(c.from_cell.as_deref()).is_none()).cloned().collect();
    p.connects = Connects::from_vec(kept);
    Ok(())
}

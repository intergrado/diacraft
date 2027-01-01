//! The filled diamonds of a drawing that was read: the model's numbered diamond (22) is hollow, so the reader lists the ends that were filled
//! (`Report::filled_ends`) and this step gives them one of DiaCraft's own filled diamonds, hidden masters that a `USE` names, at the size class that makes it as long as
//! the hollow one, and takes each off the count of the approximated marks. **Each master is brought once**, and only when what they add fits the room of the open beside
//! the model: else the ends keep the hollow diamond and stay counted.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, MAX_SHAPE_DEPTH, ShapeList};
use diacraft_mxfile::report::warn;
use diacraft_mxfile::{Diamond, FilledEnd, Report};
use diacraft_sheetxml::model::held_bytes_of;

use crate::stencil::Units;
use crate::stencil::model::line_ends::{bring_diamond, custom_end_cell};

/// The ends wanted on one page, by the connector's shape id.
type Wanted<'a> = HashMap<u32, Vec<&'a FilledEnd>>;

/// Gives the connectors of `doc` whose ends `report` lists as filled diamonds DiaCraft's filled diamonds, within `room` bytes for the model (see the module documentation).
pub(crate) fn draw_filled_ends(doc: &mut Document, report: &mut Report, room: u64) {
    let ends = std::mem::take(&mut report.filled_ends);
    let wanted_masters: Vec<Diamond> =
        [Diamond::Long, Diamond::Short].into_iter().filter(|diamond| ends.iter().any(|end| end.diamond == *diamond)).collect();
    if wanted_masters.is_empty() || !masters_fit(doc, &wanted_masters, room) {
        return;
    }
    let units = Units::of_drawing(Some(doc));
    let mut arrows: HashMap<Diamond, Cell> = HashMap::new();
    for diamond in wanted_masters {
        let Ok(formula) = bring_diamond(doc, units, diamond) else { return };
        arrows.insert(diamond, custom_end_cell(&formula));
    }
    let mut pages: BTreeMap<usize, Wanted<'_>> = BTreeMap::new();
    for end in &ends {
        let Ok(position) = usize::try_from(end.page) else { continue };
        pages.entry(position).or_default().entry(end.id).or_default().push(end);
    }
    let mut drawn: Vec<&FilledEnd> = Vec::with_capacity(ends.len());
    for (position, mut wanted) in pages {
        let Some(page) = doc.pages.get_mut(position) else { continue };
        draw_on(&mut Arc::make_mut(page).shapes, &mut wanted, &arrows, &mut drawn, 1);
    }
    for end in drawn {
        report.take_noted(warn::ARROW_APPROXIMATED, end.case.as_deref());
    }
}

/// Whether the model holds what the masters of `diamonds` add: the size of a drawing that has only them, beside the model as it is, is within `room`.
fn masters_fit(doc: &Document, diamonds: &[Diamond], room: u64) -> bool {
    let mut trial = Document::new_blank();
    let blank = held_bytes_of([&trial], u64::MAX);
    if diamonds.iter().any(|diamond| bring_diamond(&mut trial, Units::Us, *diamond).is_err()) {
        return false;
    }
    let masters = held_bytes_of([&trial], u64::MAX).saturating_sub(blank);
    held_bytes_of([doc], room).saturating_add(masters) <= room
}

/// Writes the cell of its diamond, and its size class, in the arrow cells of the shapes of `list` and of their members that `wanted` names, and lists the ends written in `drawn`.
fn draw_on<'a>(list: &mut ShapeList, wanted: &mut Wanted<'a>, arrows: &HashMap<Diamond, Cell>, drawn: &mut Vec<&'a FilledEnd>, depth: usize) {
    if depth > MAX_SHAPE_DEPTH {
        return;
    }
    for at in 0..list.len() {
        if wanted.is_empty() {
            return;
        }
        let Some(shape) = list.get(at) else { continue };
        if !wanted.contains_key(&shape.id) && shape.children.is_empty() {
            continue;
        }
        let Some(slot) = list.get_mut(at) else { continue };
        let shape = Arc::make_mut(slot);
        for end in wanted.remove(&shape.id).into_iter().flatten() {
            let (name, size) = if end.begin { ("BeginArrow", "BeginArrowSize") } else { ("EndArrow", "EndArrowSize") };
            let Some(cell) = arrows.get(&end.diamond) else { continue };
            let sheet = Arc::make_mut(&mut shape.sheet);
            if sheet.set_cell(&CellAddr::direct(name), cell.clone()).is_ok()
                && sheet.set_cell(&CellAddr::direct(size), Cell::number(f64::from(end.class))).is_ok()
            {
                drawn.push(end);
            }
        }
        draw_on(&mut shape.children, wanted, arrows, drawn, depth + 1);
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/drawiofile/diamonds/tests.rs"]
mod tests;

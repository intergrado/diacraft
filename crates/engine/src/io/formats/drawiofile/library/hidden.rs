//! A stand-in that the file hides stays hidden as an instance: the outline of its master is hidden, and that
//! of each member of a master that is a group.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, MAX_SHAPE_DEPTH, ShapeList, Sheet, Value};

/// Whether every outline of the stand-in `sheet` is hidden.
pub(super) fn is_hidden(sheet: &Sheet) -> bool {
    let mut sections = sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").peekable();
    let hides = |cell: Option<&Cell>| cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number) == Some(1.0);
    sections.peek().is_some() && sections.all(|section| hides(section.cells.get("NoShow")))
}

/// Hides the sections `geometry` of an outline. A sheet that has no room for a cell keeps the section shown.
pub(super) fn hide_outline(sheet: &mut Sheet, geometry: &[Option<u32>]) {
    for ix in geometry {
        sheet.set_cell(&CellAddr::in_section("Geometry", *ix, "NoShow"), on()).ok();
    }
}

/// Hides the members `list` of an instance and those below them, their texts with them.
pub(super) fn hide_members(list: &mut ShapeList, depth: usize) {
    if depth >= MAX_SHAPE_DEPTH {
        return;
    }
    for at in 0..list.len() {
        let Some(slot) = list.get_mut(at) else { break };
        let member = Arc::make_mut(slot);
        let sheet = Arc::make_mut(&mut member.sheet);
        let geometry: Vec<Option<u32>> =
            sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").map(|section| section.ix).collect();
        hide_outline(sheet, &geometry);
        sheet.set_cell(&CellAddr::direct("HideText"), on()).ok();
        hide_members(&mut member.children, depth.saturating_add(1));
    }
}

fn on() -> Cell {
    Cell::constant(Value::from_text("1"))
}

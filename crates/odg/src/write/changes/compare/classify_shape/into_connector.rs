//! What a save writes of a line of the file that it makes a connector of (`Pair::becomes_connector`): the path between its ends, and what a read makes of a `draw:connector` and not of the
//! `draw:line` it was, which DiaCraft's data then says.

use std::sync::Arc;

use diacraft_doc::{CellName, SectionKey, Shape, Sheet};

use crate::read::Affine;
use crate::write::elements::own::{self, Said, Tier2Delta};
use crate::write::elements::shapes::rebuilt_connection;
use crate::write::splice::shapes::route::{self, Route, Seg};

/// The cells that a read gives every connector, from its `draw:type`.
const ROUTE_CELLS: [&str; 2] = ["ShapeRouteStyle", "ConLineRouteExt"];

/// The route of the connector whose cells are `sheet`, in a group whose map to the page is `outer`: the line that its rows draw where that has corners, and else the straight one between its two ends, wherever the frame of the rows has them. `None` for a line that draws none
/// and for ends that are no numbers. What is looked at is counted in `steps`.
pub(super) fn route(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Route> {
    if route::draws_no_line(sheet) {
        return None;
    }
    let drawn = route::in_model(sheet, outer, steps);
    if let Some(segs) = drawn.filter(|segs| !matches!(segs.as_slice(), [Seg::Move(_), Seg::Line(_)])) {
        return Some(Route::Path(segs));
    }
    let [begin, end] = own::ends(sheet, outer)?;
    Some(Route::Path(vec![Seg::Move(begin), Seg::Line(end)]))
}

/// `delta` with what the data of the connector says beside its element:
///
/// * **the route cells, and the mark of a route that DiaCraft may make again**: a read gives both to every connector. A line has neither, so nothing routes it;
/// * its rows, which follow its two ends by their formulas: a read of the path has their places alone;
/// * its connection points, where they are not the four that every shape is read with: a `draw:connector` keeps no others;
/// * the flat ends of a style that names no cap: a read gives them to a line and to no connector.
///
/// The cells of its words are [`super::word_block`]'s. `base` is the shape as the file has it, `sheet` the cells of the shape as it is saved.
pub(super) fn beside_the_element(base: &Shape, sheet: &Sheet, delta: Option<Tier2Delta>) -> Tier2Delta {
    let mut delta = delta.unwrap_or_default();
    for name in ROUTE_CELLS {
        let key = CellName::new(name);
        delta.removed_cells.retain(|gone| gone != name);
        own::carry(&mut delta, &key, sheet.cells.get(&key));
    }
    for name in ["Geometry", crate::sections::USER] {
        carry_sections(&mut delta, sheet, name);
    }
    if !rebuilt_connection(sheet, false) {
        carry_sections(&mut delta, sheet, "Connection");
    }
    let cap = CellName::new("LineCap");
    if let Some(cell) = sheet.cells.get(&cap).filter(|_| names_no_cap(base)) {
        own::carry(&mut delta, &cap, Some(cell));
        delta.restated.retain(|(name, _)| *name != "LineCap");
        delta.restated.push(("LineCap", Said::Unjudged));
    }
    delta
}

/// Puts the sections of `sheet` called `name` in `delta`, whole; says that there is none where the sheet has none.
fn carry_sections(delta: &mut Tier2Delta, sheet: &Sheet, name: &str) {
    let mut found = false;
    for section in sheet.sections.iter().filter(|section| section.name.as_str() == name) {
        found = true;
        if !delta.sections.iter().any(|held| held.name == section.name && held.ix == section.ix) {
            delta.sections.push(Arc::clone(section));
        }
    }
    let first = SectionKey::new(name, (name == "Geometry").then_some(0));
    if !found && !delta.removed_sections.contains(&first) {
        delta.removed_sections.push(first);
    }
}

/// Whether the styles of the line in the file named no cap, so that its flat ends are the reader's.
fn names_no_cap(base: &Shape) -> bool {
    let held = base.ext.get().map(|ext| ext.odf.held.as_slice()).unwrap_or_default();
    held.iter().any(|held| held.attrs.get("svg:stroke-linecap") == Some(""))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/changes/compare/classify_shape/into_connector/tests.rs"]
mod tests;

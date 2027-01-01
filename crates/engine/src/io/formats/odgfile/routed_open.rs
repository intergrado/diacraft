//! **The routes of the connectors that an `.odg` holds no path of** (`docs/commands/file.md`). A file of ODF 1.0 or 1.1 has no place for a path, and other
//! programs leave it out: the element says the ends and the kind, and the reader has a straight line there. Such a connector is routed when the file is opened, as an import routes one of its kind
//! between these ends (past no shape but the two it is glued to), with the line jumps of the page and its words on the route. One whose element says a
//! `draw:line-skew` has the route the skew says ([`skewed_routes`]).
//!
//! **The open is no edit.** The file's index is given the routed pages as what the file reads as ([`diacraft_odg::ShapeIndex::hold_routed`]), so a save finds nothing to write, and the check of a save
//! opens the file through here too, or gives a file that it reads in parts the same routes ([`RoutesSaved`]). **Nothing else of the drawing is changed**: the routing works on a copy, and only the rows
//! of these connectors and the place of their words are taken from it. A connector with a path in the file keeps that path and gets no jump over one that is routed here.
//!
//! **Cost**: one routing of each page that has such connectors, all within the evaluator's steps of one edit and [`MAX_ROUTED_PER_EDIT`] connectors in the order of the file. A connector past them, and
//! one the engine makes no route for, keeps the straight line.

mod in_parts;
mod skewed_routes;

pub(crate) use in_parts::RoutesSaved;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::Budget;
use diacraft_doc::{Cell, CellAddr, CellName, DocError, Document, Page, Section, Shape, Value};
use diacraft_odg::ReadReport;

use crate::calc_index::{InUse, KeptIndex};
use crate::draw::{self, GivenRoutes, MAX_ROUTED_PER_EDIT};
use skewed_routes::skewed_routes;

/// The section a route is in.
const ROUTE: &str = "Geometry";

/// The cells that place the words of a connector. Their turn (`TxtAngle`) is the one the file was read with, and the open does not change it.
const WORDS: [&str; 5] = ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtHeight"];

/// Routes the connectors that `report` lists in `doc`, the drawing just read, and has the index of the report hold the routed pages. → how many keep a straight line for want of a route.
pub(super) fn route(doc: &mut Document, report: &mut ReadReport) -> usize {
    let listed = std::mem::take(&mut report.unrouted);
    if listed.is_empty() {
        return 0;
    }
    let mut pages: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
    let tried = listed.get(..MAX_ROUTED_PER_EDIT).unwrap_or(&listed);
    for one in tried {
        pages.entry(one.page).or_default().push(one.id);
    }
    // The commits of many pages do not each walk the whole drawing for the cells that read across pages.
    let kept = KeptIndex::default();
    let _index = InUse::enter(&kept);
    let mut steps = Budget::DEFAULT_STEPS;
    let mut routed = 0_usize;
    let skewed = skewed_routes(doc, tried);
    let none = GivenRoutes::default();
    for (at, ids) in pages {
        let Some(page) = doc.pages.get(at).map(|page| page.id) else { continue };
        routed = routed.saturating_add(route_page(doc, page, (&ids, skewed.get(&at).unwrap_or(&none)), &mut steps));
    }
    report.index.hold_routed(doc);
    let left = listed.len().saturating_sub(routed);
    report.unrouted = listed;
    left
}

/// Routes the connectors `ids` of page `page`, those in `skewed` as the file says, taking the steps of it off `steps`. Each that has its route says beside it that the file has no path, so that a drawing
/// that goes through another format comes back with none. → how many were given a route.
fn route_page(doc: &mut Document, page: u32, (ids, skewed): (&[u32], &GivenRoutes), steps: &mut u64) -> usize {
    let mut drawn = doc.clone();
    // A page the engine will not route is as it was read.
    let Ok(done) = draw::route_given(&mut drawn, page, ids, skewed, steps) else { return 0 };
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let Ok(places) = draw::find_named(&drawn, page, &wanted) else { return 0 };
    let glued = doc.page(page).map(glued_ends).unwrap_or_default();
    for at in places.values() {
        if let (Some(from), Some(to)) = (drawn.shape(at), draw::shape_mut(doc, page, &at.path)) {
            let ends = glued.get(&to.id).copied().unwrap_or_default();
            take_route(from, to, ends);
        }
    }
    done.routed
}

/// Which ends of the connectors of `page` are glued by their elements, the begin first, by the `ID` of the connector. One that is not in it has no end glued.
fn glued_ends(page: &Page) -> HashMap<u32, [bool; 2]> {
    let (glued, _) = diacraft_odg::glued_ends(page);
    glued.into_iter().map(|(id, ends)| (id, ends.map(|end| end.is_some()))).collect()
}

/// Gives the connector `to` the route of `from`, the same one as the routing left it, and the place its words have there. Beside the route stands the record that the file has no path, with the ends
/// that are `glued` there, the begin first. `from` may hold no route, and `to` may have no room for the cells: then it is left as it was.
fn take_route(from: &Shape, to: &mut Shape, glued: [bool; 2]) {
    let mut routed = Shape::clone(to);
    if put_route(from, &mut routed).unwrap_or(false) {
        diacraft_odg::hold_no_path(&mut routed, glued);
        *to = routed;
    }
}

/// [`take_route`] through the writers of the model, so that each unknown node of the file stays behind the cell or the section it followed. **The route is a line and no area**: it has `NoFill` 1, as
/// that of a connector DiaCraft adds, for the style of a connector may have a fill, which the straight line of the reader did not show. **A connector with no words has the place of words too**: those that are
/// typed on it stand where they stand when the file that holds them is opened.
fn put_route(from: &Shape, to: &mut Shape) -> Result<bool, DocError> {
    let is_route = |section: &Section| section.name.as_str() == ROUTE;
    let mut route: BTreeMap<Option<u32>, Arc<Section>> = BTreeMap::new();
    for held in from.sheet.sections.iter().filter(|section| is_route(section)) {
        let mut section = Section::clone(held);
        section.put_cell(&CellName::new("NoFill"), Cell::constant(Value::from_text("1")))?;
        route.entry(section.ix).or_insert_with(|| Arc::new(section));
    }
    if route.is_empty() {
        return Ok(false);
    }
    let mut counted = to.counted_sheet();
    counted.remove_sections(|section| is_route(section) && !route.contains_key(&section.ix));
    // A section that is put in the place of the one of its number leaves the nodes before it and behind it where they are.
    for slot in counted.sheet.sections.iter_mut().filter(|slot| is_route(slot)) {
        if let Some(section) = route.remove(&slot.ix) {
            *slot = section;
        }
    }
    for (ix, section) in route {
        counted.insert_geometry_section(ix.unwrap_or(u32::MAX), section);
    }
    for name in WORDS {
        if let Some(cell) = from.sheet.cells.get(name) {
            counted.set_cell(&CellAddr::direct(name), cell.clone())?;
        }
    }
    Ok(true)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/routed_open/tests.rs"]
mod tests;

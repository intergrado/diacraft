//! What a drag of shapes does to the connectors glued to them, for a window that shows the drag before the button is let go: which connectors go along, which are pulled, and the path
//! that each pulled one would have.
//!
//! Nothing here changes the drawing. The paths are read from a copy whose shapes were moved as `shape.move` moves them, so they are the ones that the release gives.

use std::collections::{BTreeMap, HashMap};

use diacraft_doc::{Connect, Document, ShapeType, SheetRef};

use super::P;
use crate::calc_index::SharedSteps;
use crate::draw::connectors::Which;
use crate::draw::glue::from_odg;
use crate::draw::hand::{ConnectorPath, connector_path};
use crate::draw::line_kinds;
use crate::draw::odg_glue::is_odg_drawing;
use crate::draw::read::{Reader, units_per_inch};
use crate::draw::route::spacing::Spacing;
use crate::draw::rows::cubic::curved_line;
use crate::draw::scan;
use crate::draw::shapes::{move_shapes_held, subtree_ids};
use crate::draw::style::{PathStyle, RouteStyle, path_style, route_style};
use crate::theme::PREVIEW_STEPS;

/// The connectors that a drag of shapes touches and that are not dragged themselves, in the order of their `ID`s.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DraggedConnectors {
    /// The connectors with both ends glued to shapes that are dragged: they go along. With each, the shapes that its begin and its end are on.
    pub along: Vec<(u32, [u32; 2])>,
    /// The connectors with one end glued to a shape that is dragged: with each, the shape that its begin and its end go with, `None` for the end that stays.
    pub pulled: Vec<(u32, [Option<u32>; 2])>,
}

/// The connectors that a drag of the shapes `ids` of `page` touches. One pass over the glue of the page, however many shapes there are.
pub fn dragged_connectors(doc: &Document, page: u32, ids: &[u32]) -> DraggedConnectors {
    let mut out = DraggedConnectors::default();
    let Some(rows) = doc.page(page).map(|page| &page.connects).filter(|rows| !rows.is_empty()) else { return out };
    let dragged = with_members(doc, page, ids);
    // The shape each end goes with. An end that is free, or glued to a shape that stays, goes with none.
    let mut ends: BTreeMap<u32, [Option<u32>; 2]> = BTreeMap::new();
    for row in rows.iter().filter(|row| row.is_an_end() && !dragged.contains_key(&row.from_sheet)) {
        let at = usize::from(matches!(row.from_cell.as_deref(), Some("EndX" | "EndY")));
        if let (Some(by), Some(end)) = (dragged.get(&row.to_sheet), ends.entry(row.from_sheet).or_default().get_mut(at)) {
            *end = Some(*by);
        }
    }
    for (id, ends) in ends {
        match ends {
            [Some(begin), Some(end)] => out.along.push((id, [begin, end])),
            [None, None] => {}
            ends => out.pulled.push((id, ends)),
        }
    }
    out
}

/// How many shapes the shapes `ids` of `page` are, the members of groups counted.
pub fn shapes_inside(doc: &Document, page: u32, ids: &[u32]) -> usize {
    with_members(doc, page, ids).len()
}

/// The shapes `ids` of `page` and every shape inside one of them, each with the one that is named.
fn with_members(doc: &Document, page: u32, ids: &[u32]) -> HashMap<u32, u32> {
    let mut found = HashMap::new();
    let Ok(named) = scan::Named::of(doc, page, ids.iter().copied()) else { return found };
    for id in ids {
        let Some(shape) = named.get(*id).and_then(|at| doc.shape(at)) else { continue };
        for inside in subtree_ids(shape) {
            found.entry(inside).or_insert(*id);
        }
    }
    found
}

/// The paths that the connectors `connectors` would have with the shapes `ids` of `page` moved by `delta`, in paper inches: worked out on a copy, within the steps a preview may take. A
/// connector that has no path of its own (its rows are another program's) is left out, and so is every one where the move is refused.
pub fn dragged_paths(doc: &Document, page: u32, ids: &[u32], delta: P, connectors: &[u32]) -> Vec<(u32, ConnectorPath)> {
    let k = units_per_inch(doc, page);
    let mut moved = doc.clone();
    let _steps = SharedSteps::enter(PREVIEW_STEPS);
    if move_shapes_held(&mut moved, page, ids, delta.0 * k, delta.1 * k).is_err() {
        return Vec::new();
    }
    connectors.iter().filter_map(|id| Some((*id, path_in_inches(&moved, page, *id, k)?))).collect()
}

/// The line, in paper inches, that a connector would draw between the free places `ends` of `page`, its begin's and its end's, for a window that shows it before the button is let go: a new one, which
/// goes by the page, or with `of` a connector and the end of it that is dragged. `None` for one that is straight there or whose way another rule says: a connector of another style or edited by hand, one
/// whose other end is glued, and one of an `.odg` drawing. What stands in the way of the line is not looked at.
pub fn free_line(doc: &Document, page: u32, of: Option<(u32, Which)>, ends: [P; 2]) -> Option<Vec<P>> {
    let reader = Reader::new(doc);
    let sheet = match of {
        None => SheetRef::Page(page),
        Some((id, dragged)) => {
            // A drawn line is no connector: nothing routes it.
            let at = reader.find(page, id).filter(|at| at.path.len() == 1 && line_kinds(doc, page, &[id]).0)?;
            let other = if dragged == Which::Begin { "End" } else { "Begin" };
            // An end that a guide holds, or a shape that is gone, is a free end for the release too.
            let is_on_a_shape = |id| reader.find(page, id).and_then(|at| doc.shape(&at)).is_some_and(|shape| shape.kind != ShapeType::Guide);
            let is_held = |row: &Connect| {
                row.from_sheet == id && row.from_cell.as_deref().is_some_and(|cell| cell.starts_with(other)) && is_on_a_shape(row.to_sheet)
            };
            let is_odg = from_odg(&reader, &at);
            let sheet = SheetRef::Shape(at);
            if is_odg || doc.page(page)?.connects.iter().any(is_held) || reader.number(&sheet, "ConFixedCode") != 0.0 {
                return None;
            }
            sheet
        }
    };
    let spacing = Spacing::of(&reader, page);
    let line = (!is_odg_drawing(doc) && route_style(&reader, page, &sheet) == RouteStyle::RightAngle).then(|| spacing.free_line_on_page())?;
    let style = path_style(&reader, page, &sheet);
    let k = units_per_inch(doc, page);
    let (corners, _) = line.route((ends[0].0 * k, ends[0].1 * k), (ends[1].0 * k, ends[1].1 * k));
    let drawn = if style == PathStyle::Curved { curved_line(&corners) } else { corners };
    Some(drawn.into_iter().map(|p| (p.0 / k, p.1 / k)).collect())
}

/// The path of connector `id` as it is, in paper inches. `None` for one that has no path of its own.
pub fn resting_path(doc: &Document, page: u32, id: u32) -> Option<ConnectorPath> {
    path_in_inches(doc, page, id, units_per_inch(doc, page))
}

/// The path of connector `id`, `k` drawing units to the inch.
fn path_in_inches(doc: &Document, page: u32, id: u32, k: f64) -> Option<ConnectorPath> {
    let mut path = connector_path(doc, page, id)?;
    for point in &mut path.points {
        *point = (point.0 / k, point.1 / k);
    }
    path.standoff = (path.standoff.0 / k, path.standoff.1 / k);
    Some(path)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/dragged/tests.rs"]
mod tests;

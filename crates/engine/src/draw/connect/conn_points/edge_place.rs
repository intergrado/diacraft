//! A place on the edge of a shape, or at a handle of its box, that an end is glued to (`docs/commands/connectors.md`, "Glue to the edge of a shape").
//!
//! The edge is the outline that the shape's own `Geometry` sections draw, curves as they are and not flattened, read in the shape's own frame as the doubled points read it
//! ([`super::edges`]). A section that shows nothing (`NoShow`) or that takes no snap (`NoSnap`) gives no edge.

use diacraft_doc::{Cell, CellAddr, ShapeRef, SheetRef};
use diacraft_geom::kurbo::Point;

use super::auto_point::AutoPoint;
use super::edges::{Edge, OutlineWork, outline_of};
use super::layout::outward;
use crate::draw::connector_glue::SAME_POINT;
use crate::draw::connectors::exact_formula_cell;
use crate::draw::route::{P, distance};
use crate::draw::rows::length;
use crate::draw::{Problem, Reader};

/// The places a share of the box is written to: twelve, a thousandth of the billionth that two places on paper may differ by.
const SHARE_PLACES: f64 = 1.0e12;

/// A place on the edge of a shape, or at the middle handle of a side of its box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EdgePlace {
    /// Where it is on the page, in drawing units.
    pub at: P,
    /// The number of the connection point the shape has there already, whoever made it.
    pub point: Option<u32>,
    /// Where it is in the frame of the shape, and the size of the box the frame is of.
    pub local: P,
    size: P,
    /// The unit vector into the shape there, in its frame: 0 and 0 on an open line, which has no inside.
    into: P,
}

impl EdgePlace {
    /// The place of shape `id`, at `at` on `page`, that an end let go at `toward` is glued to: the middle handle of a side of its box where `toward` is on one that the outline does not pass,
    /// else the place on the edge nearest ([`EdgePlace::nearest`]).
    pub(crate) fn on(reader: &Reader<'_>, page: u32, id: u32, at: &ShapeRef, toward: P) -> Result<EdgePlace, Problem> {
        let edge = EdgePlace::nearest(reader, page, id, at, toward);
        let near = SAME_POINT * reader.units_per_inch(page);
        let passed = |handle: &EdgePlace| edge.as_ref().is_ok_and(|edge| distance(edge.at, handle.at) <= near);
        match EdgePlace::side_middle(reader, page, at, toward).filter(|handle| !passed(handle)) {
            Some(handle) => Ok(handle),
            None => edge,
        }
    }

    /// The place on the edge of shape `id`, at `at` on `page`, nearest `toward`, a place of the page in drawing units. Refused in words for a shape that draws no edge and for one whose outline
    /// is past what a call reads.
    pub(crate) fn nearest(reader: &Reader<'_>, page: u32, id: u32, at: &ShapeRef, toward: P) -> Result<EdgePlace, Problem> {
        let sheet = SheetRef::Shape(at.clone());
        let mut work = OutlineWork::default();
        let outline = outline_of(reader, at, &mut work).map_err(|skip| Problem::failed(skip.words(id)))?;
        let wanted = reader.pose(&sheet).down(reader.point_from_page(at, toward));
        let mut best: Option<(f64, &Edge, f64)> = None;
        for edge in outline.edges.iter().filter(|edge| takes_snap(reader, &sheet, edge)) {
            let within = best.map_or(f64::INFINITY, |(least, _, _)| least);
            let near = edge.nearest_within(Point::new(wanted.0, wanted.1), within, &mut work).map_err(|skip| Problem::failed(skip.words(id)))?;
            // The first of equals: at a corner, the edge drawn first.
            if let Some(near) = near.filter(|near| near.distance < within) {
                best = Some((near.distance, edge, near.along));
            }
        }
        let (_, edge, along) = best.ok_or_else(|| Problem::bad(format!("shape {id} draws no edge to glue to")))?;
        // A place at an end of the edge is the end, to the last digit, so that a corner is a whole share of the box.
        let near = SAME_POINT * reader.units_per_inch(page);
        let along = if along <= near { 0.0 } else { along };
        let along = if edge.length - along <= near { edge.length } else { along };
        let place = edge.place_at(along, &mut work).map_err(|skip| Problem::failed(skip.words(id)))?;
        let into = match (place.tangent, edge.run_area) {
            (Some(way), Some(area)) => {
                let out = outward((way.x, way.y), area);
                (-out.0, -out.1)
            }
            _ => (0.0, 0.0),
        };
        let size = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
        let local = (on_share(place.point.x, size.0), on_share(place.point.y, size.1));
        let on_page = reader.to_page(at, local);
        if !(on_page.0.is_finite() && on_page.1.is_finite()) {
            return Err(Problem::failed(format!("shape {id} has no frame to put a point in")));
        }
        Ok(EdgePlace { at: on_page, point: point_there(reader, at, on_page, near), local, size, into })
    }

    /// The middle handle of a side of the box of the shape at `at` that `toward` is on, both on `page` in drawing units, whatever the shape draws there: it faces across the side, into the box.
    /// `None` away from the four, and for a shape with two ends, whose handles are its ends.
    pub(crate) fn side_middle(reader: &Reader<'_>, page: u32, at: &ShapeRef, toward: P) -> Option<EdgePlace> {
        let sheet = SheetRef::Shape(at.clone());
        if reader.is_one_d(&sheet) {
            return None;
        }
        let near = SAME_POINT * reader.units_per_inch(page);
        let (w, h) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
        let sides = [((0.5, 0.0), (0.0, 1.0)), ((1.0, 0.5), (-1.0, 0.0)), ((0.5, 1.0), (0.0, -1.0)), ((0.0, 0.5), (1.0, 0.0))];
        sides.into_iter().find_map(|(share, into): (P, P)| {
            let local = (share.0 * w, share.1 * h);
            let on_page = reader.to_page(at, local);
            let found = distance(on_page, toward) <= near;
            found.then(|| EdgePlace { at: on_page, point: point_there(reader, at, on_page, near), local, size: (w, h), into })
        })
    }

    /// The vertex of shape `id`, at `at`, nearest `toward` and within `reach` of it, both on the page in drawing units: where one piece of its outline ends, which is a corner, an end of an open
    /// path or a place between two pieces of a line. A closed curve has none, and nor has a curve between its ends, whatever pieces it is drawn by.
    pub(crate) fn vertex(reader: &Reader<'_>, id: u32, at: &ShapeRef, toward: P, reach: f64) -> Result<Option<P>, Problem> {
        let sheet = SheetRef::Shape(at.clone());
        let outline = outline_of(reader, at, &mut OutlineWork::default()).map_err(|skip| Problem::failed(skip.words(id)))?;
        let wanted = reader.pose(&sheet).down(reader.point_from_page(at, toward));
        let mut best: Option<(f64, P)> = None;
        for edge in outline.edges.iter().filter(|edge| !edge.is_closed() && takes_snap(reader, &sheet, edge)) {
            for end in [edge.start(), edge.end()] {
                let place = (end.x, end.y);
                let far = distance(place, wanted);
                if far <= reach && best.is_none_or(|(least, _)| far < least) {
                    best = Some((far, place));
                }
            }
        }
        Ok(best.map(|(_, place)| reader.to_page(at, place)))
    }

    /// The connection point that glue adds there: a share of the box on each axis, facing into the shape.
    pub(crate) fn made(&self) -> AutoPoint {
        AutoPoint { x: share_cell("Width", self.local.0, self.size.0), y: share_cell("Height", self.local.1, self.size.1), into: self.into }
    }
}

/// The number of the connection point that the shape at `at` has within `near` of `place`, on the page in drawing units, whoever made it.
fn point_there(reader: &Reader<'_>, at: &ShapeRef, place: P, near: f64) -> Option<u32> {
    reader.connection_points(at).iter().find(|p| distance((p.x, p.y), place) <= near).map(|p| p.index)
}

/// Whether the section that drew `edge` takes a snap: its `NoSnap` is 0.
fn takes_snap(reader: &Reader<'_>, sheet: &SheetRef, edge: &Edge) -> bool {
    reader.addr_number(sheet, &CellAddr::in_section("Geometry", edge.section_ix, "NoSnap")) == 0.0
}

/// The share that `value` is of the box's `size`, in the places it is written with: `None` for a box of no size.
fn share(value: f64, size: f64) -> Option<f64> {
    let share = (value / size * SHARE_PLACES).round() / SHARE_PLACES;
    share.is_finite().then_some(share + 0.0)
}

/// `value` as the share of `size` that is written for it says, so that the end is at the very place the row works out to.
fn on_share(value: f64, size: f64) -> f64 {
    share(value, size).map_or(value, |share| share * size)
}

/// The cell of a place `value` along the box's `size`, which `of` names: `Width*0.25`, or a plain length for a box of no size.
fn share_cell(of: &str, value: f64, size: f64) -> Cell {
    share(value, size).map_or_else(|| length(value), |share| exact_formula_cell(&format!("{of}*{share}"), share * size))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/conn_points/edge_place/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/connect/conn_points/edge_place/kani_proofs.rs"]
mod kani_proofs;

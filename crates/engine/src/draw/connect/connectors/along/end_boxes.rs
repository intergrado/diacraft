//! What the boxes under Glue to make of an end that is let go on a shape (`docs/commands/connectors.md`, "Glue to the edge of a shape"), for the commands' `snap` and for a window.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::super::{End, candidates};
use super::LetGo;
use crate::draw::conn_points::edge_place::EdgePlace;
use crate::draw::connector_glue::{SAME_POINT, takes_places};
use crate::draw::read::Reader;
use crate::draw::routable::points_only_at;
use crate::draw::route::{P, distance};
use crate::draw::{glue_end, glue_shape, table_holding, units_per_inch};
use crate::snap::SnapSettings;

/// How far from its place on the shape a pull may leave an end, and how much farther than its strength an outline is still met, in screen pixels: what rounding does to either.
const SLACK_PIXELS: f64 = 0.5;

/// The boxes under Glue to that make places of a shape to glue to, and whose end asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndBoxes {
    /// Whether the end is that of a connector, which takes the whole of a shape at a corner that no box glues it to, and not that of a line.
    pub connector: bool,
    /// Shape vertices.
    pub vertices: bool,
    /// Shape handles.
    pub handles: bool,
    /// Shape geometry.
    pub geometry: bool,
    /// Guides or Connection points: they make no such place, but at a corner any ticked box but Shape vertices gives a connector the whole of the shape.
    pub others: bool,
}

impl EndBoxes {
    /// How near a corner a connector's end is at the corner, in screen pixels, where no box that is ticked pulls it there from farther.
    pub const CORNER_PIXELS: u16 = 5;

    /// The boxes as `settings` has them ticked, for the end of a connector or of a line.
    pub fn of(settings: &SnapSettings, connector: bool) -> EndBoxes {
        let others = settings.glue_guides || settings.glue_connection_points;
        EndBoxes { connector, vertices: settings.glue_vertices, handles: settings.glue_handles, geometry: settings.glue_geometry, others }
    }

    /// Whether a vertex takes the end with the whole of its shape: a connector's, while Shape vertices is clear, which glues it to the vertex, and any other box is ticked.
    pub fn takes_corners(&self) -> bool {
        self.connector && !self.vertices && (self.handles || self.geometry || self.others)
    }

    /// What an end let go on shape `shape` of `page` is glued to, a place of it in paper inches as those of `let_go` are: the vertex there while Shape vertices is ticked, else for a
    /// connector the whole of the shape at a corner, and the middle handle of a side while Shape handles is and the place on the edge while Shape geometry is,
    /// but for an end or a bend of a line. `None` where no box that is ticked takes the end: it stays free. `except` is the
    /// connector or the line whose end it is.
    pub fn glue(&self, doc: &Document, page: u32, shape: u32, let_go: &LetGo, except: Option<u32>) -> Option<End> {
        // A cell of a table takes no such glue.
        if table_holding(doc, page, shape) != shape {
            return None;
        }
        let (k, reader) = (units_per_inch(doc, page), Reader::new(doc));
        let at = reader.find(page, shape)?;
        let in_units = |(x, y): P| (x * k, y * k);
        let (pulled, pointer, pixel) = (in_units(let_go.pulled), in_units(let_go.pointer), let_go.pixel * k);
        let place = |toward: P, reach: f64| place_on(&reader, page, shape, toward, reach, except);
        let same = SAME_POINT * k;
        let on_vertex = || {
            let vertex = vertex(&reader, (shape, &at), pulled, same).filter(|_| self.vertices)?;
            place(vertex, same)
        };
        let whole = || {
            let at_corner = self.connector && self.at_corner(&reader, (shape, &at), pulled, (same, pixel));
            if at_corner { whole_of(&reader, page, (shape, &at), (pulled, SLACK_PIXELS * pixel), except) } else { None }
        };
        let on_handle = || {
            let handle = EdgePlace::side_middle(&reader, page, &at, pulled).filter(|_| self.handles)?;
            place(handle.at, same)
        };
        let on_edge = || {
            let met = || place(pointer, (f64::from(let_go.strength) + SLACK_PIXELS) * pixel);
            let end = if self.geometry { place(pulled, SLACK_PIXELS * pixel).or_else(met) } else { None };
            // No end and no bend of the path of a line takes an end so.
            end.filter(
                |end| !matches!(end, End::Along { x, y, .. } if is_line(&reader, &at) && vertex(&reader, (shape, &at), (*x, *y), same).is_some()),
            )
        };
        on_vertex().or_else(whole).or_else(on_handle).or_else(on_edge).map(|end| match end {
            End::Along { id, x, y } => End::Along { id, x: x / k, y: y / k },
            whole => whole,
        })
    }

    /// Whether `place`, in drawing units, is at a corner of the shape that gives a connector the whole of it: within [`EndBoxes::CORNER_PIXELS`], each `pixel` drawing units, of a vertex of its
    /// path while Shape vertices is clear, or on a corner of its box, within `same`, while Shape handles is ticked. A path that is open has no whole to take, so a vertex of one with a box counts
    /// only for Shape geometry, which glues to it, and one of a line or a connector for none.
    fn at_corner(&self, reader: &Reader<'_>, shape: (u32, &ShapeRef), place: P, (same, pixel): (f64, f64)) -> bool {
        let has_corners = self.takes_corners() && !is_line(reader, shape.1) && (self.geometry || !takes_places(reader, shape.1));
        (has_corners && vertex(reader, shape, place, f64::from(EndBoxes::CORNER_PIXELS) * pixel).is_some())
            || (self.handles && reader.corners(shape.1).iter().any(|corner| distance(*corner, place) <= same))
    }
}

/// The end of a connector that names a place of a shape: the whole of the shape where the place is a corner of it and the drawing has Shape vertices clear, as a person's end there is.
/// Any other end, and one on a shape that takes no glue as a whole, is as it was. `except` is the connector whose end it is.
pub(crate) fn connector_end(doc: &Document, page: u32, end: End, except: Option<u32>) -> End {
    let End::Along { id, x, y } = end else { return end };
    let reader = Reader::new(doc);
    let whole = || {
        let (at, same) = (reader.find(page, id)?, SAME_POINT * units_per_inch(doc, page));
        let Some(End::Along { x, y, .. }) = place_on(&reader, page, id, (x, y), f64::INFINITY, except) else { return None };
        vertex(&reader, (id, &at), (x, y), same)?;
        whole_of(&reader, page, (id, &at), ((x, y), same), except)
    };
    if SnapSettings::of(doc).glue_vertices || table_holding(doc, page, id) != id { end } else { whole().unwrap_or(end) }
}

/// The vertex of the path of the shape nearest `place` and within `reach` of it, in drawing units. `None` for a shape whose outline cannot be read.
fn vertex(reader: &Reader<'_>, (id, at): (u32, &ShapeRef), place: P, reach: f64) -> Option<P> {
    EdgePlace::vertex(reader, id, at, place, reach).ok().flatten()
}

/// Whether the shape at `at` is a line or a connector: one with two ends.
fn is_line(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    reader.is_one_d(&SheetRef::Shape(at.clone()))
}

/// The end at the place of shape `id` nearest `toward`, a point that glue makes or finds there, when it is within `reach`, all in drawing units: on the class for a row of one. `None` too where the
/// shape takes no such glue.
fn place_on(reader: &Reader<'_>, page: u32, id: u32, toward: P, reach: f64, except: Option<u32>) -> Option<End> {
    let End::Along { id, x, y } = glue_end(reader.doc(), page, End::Along { id, x: toward.0, y: toward.1 }) else { return None };
    let end = End::Along { id, x, y };
    let at = candidates(reader, page, &end, except, &end).ok()?.first()?.at;
    (distance(at, toward) <= reach).then_some(End::Along { id, x: at.0, y: at.1 })
}

/// The end on the whole of the shape: of the class for a row of one, and at `place` of its path, within `reach`, for a connector or a line, which has no whole. `None` where the
/// shape takes no such glue, as a container takes none at a corner.
fn whole_of(reader: &Reader<'_>, page: u32, (id, at): (u32, &ShapeRef), (place, reach): (P, f64), except: Option<u32>) -> Option<End> {
    if takes_places(reader, at) {
        return place_on(reader, page, id, place, reach, except);
    }
    let id = glue_shape(reader.doc(), page, id);
    if points_only_at(reader, &reader.find(page, id)?) {
        return None;
    }
    let whole = End::Shape { id, point: None };
    candidates(reader, page, &whole, except, &whole).is_ok().then_some(whole)
}

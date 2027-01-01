//! What the crossing tests and the routings of one call share: where each end of the connectors the call tries is glued, from **one pass over the page's `Connect` rows** (the first row on either cell of an end, as `end_connect` reads it for each end, which would be a pass of its own: two for each connector routed), the shapes those rows name found with the rest of the edit's shapes (`Located`, never a search of the page each), and the connection points of each glued shape **read once for the call** ([`GluedPoints`], within [`MAX_CROSSING_POINT_ROWS`] rows for all of them).

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Connect, Document, ShapeRef, ShapeType, SheetRef};

use super::{ToRoute, note_connect_read};
use crate::draw::arrange::same_angle;
use crate::draw::behavior::PointUse;
use crate::draw::connector_glue::{DrawnPath, takes_places};
use crate::draw::connectors::{EndFacts, TO_PART_BASE};
use crate::draw::glue::{WHOLE_SHAPE, exit_at_among, point_way};
use crate::draw::hand::{self, Followed, MAX_HAND_POINTS, base_route_within, follow_ends};
use crate::draw::inner_point;
use crate::draw::line_end::LineEnd;
use crate::draw::read::{GluedPoints, Reader};
use crate::draw::route::spacing::Spacing;
use crate::draw::route::{Dir, P};
use crate::draw::route_clear;
use crate::draw::scan::Located;
use crate::draw::settle::has_error;
use crate::draw::slant_glue::{PageLengths, Whole, offers_a_point, one_on_each_side, square_box};
use crate::draw::style::{PathStyle, path_style};
use crate::draw::{Problem, units_per_inch};

/// The most rows of a fixed route the crossing test reads: 16 times the most points a hand edit gives a route ([`MAX_HAND_POINTS`]), room for line jumps
/// on its legs. A route of more rows is no route a person or DiaCraft drew: it is not read, and is held not to cross.
pub const MAX_CROSSING_ROWS: usize = 16 * MAX_HAND_POINTS;

/// The most rows of `Connection` sections the crossing tests and the routings of one call read, over the shapes the ends are glued to, each shape once (and as many
/// for the placing of the ends calc cannot work out, `glue.rs`): 256 shapes of the [`crate::snap::MAX_CONNECTION_ROWS`] rows a snap reads of one, or 16,384 rectangles of
/// four points, or one shape of 65,536 points.
pub(crate) const MAX_CROSSING_POINT_ROWS: usize = 256 * crate::snap::MAX_CONNECTION_ROWS;

/// The most points of a line's path that the ways of an end on it are read from: an end on a path of more is a free end.
const MAX_LINE_POINTS: usize = 4_096;

/// How far two routes' corners may differ and be the same route: a millionth of a drawing unit (the rows are written to nine places and carried through the connector's turn).
pub(in crate::draw) const SAME_ROUTE: f64 = 1.0e-6;

/// The cells of the two ends, the begin's first.
pub(super) const END_CELLS_BY_END: [[&str; 2]; 2] = [["BeginX", "BeginY"], ["EndX", "EndY"]];

/// The cells of the frame that are worked out from the ends.
pub(super) const FRAME_CELLS: [&str; 3] = ["PinX", "Width", "Angle"];

/// Where an end of a connector is glued: the shape and the `ToPart` of its `Connect` row.
#[derive(Clone, Copy, Debug)]
pub(super) struct Glued {
    pub(super) to: u32,
    pub(super) part: Option<u32>,
}

/// What the crossing tests and the routings of one call share: where each end of the connectors the call
/// tries is glued, from **one pass over the page's `Connect` rows** (the first row on either cell of an end, as `end_connect` reads it for each end, which would be a pass of
/// its own: two for each connector routed), the shapes those rows name found with the rest of the edit's shapes (`Located`, never a search of the page each), and the
/// connection points of each glued shape **read once for the call** ([`GluedPoints`], within [`MAX_CROSSING_POINT_ROWS`] rows for all of them).
#[derive(Debug)]
pub(crate) struct EndIndex {
    ends: HashMap<u32, [Option<Glued>; 2]>,
    points: GluedPoints,
    /// The path of each shape that an end is glued to a point of, read once for the call: `None` for one that is no connector and no line.
    lines: HashMap<u32, Option<DrawnPath>>,
    /// The drawing units to a paper inch of the page.
    per_inch: f64,
    /// What the page says of the lengths of its routes, read once for the call.
    pub(in crate::draw) spacing: Spacing,
    /// What the page says of the sides of a line between two whole shapes, read once for the call.
    pub(in crate::draw) page_lengths: PageLengths,
}

/// What the try of a connector comes to ([`EndIndex::fate`]).
#[derive(Debug, PartialEq)]
pub(crate) enum Fate {
    /// Its rows stay as they are.
    Stays,
    /// Its route is followed square: these are its corners on the page, which are written in the connector's frame (`connectors::plan_squared`).
    Square(FixedMove),
    /// A new route by the connector's style (rules 1 to 7).
    Route,
}

/// The new route and the remaining work after the endpoint formulas have been evaluated.
#[derive(Debug, PartialEq)]
pub(crate) struct FixedMove {
    pub route: Followed,
    pub same_rows: bool,
    pub bend_fraction: Option<f64>,
}

impl EndIndex {
    /// The shapes connector `id` is glued to, begin then end.
    pub(in crate::draw) fn targets(&self, id: u32) -> [Option<u32>; 2] {
        self.ends.get(&id).copied().unwrap_or_default().map(|end| end.map(|glued| glued.to))
    }

    /// Whether the ends of connector `id`, whose sheet is `sheet`, could not be worked out: a cell of its frame holds an error, or an end that a `Connect` row glues holds
    /// one. An end with no row is glued to nothing, so its error does not count and the connector stands where its saved values put it: a drawing saved with the point
    /// an end was glued to deleted is edited as any other.
    pub(crate) fn unworked(&self, reader: &Reader<'_>, sheet: &SheetRef, id: u32) -> bool {
        self.targets(id)
            .iter()
            .zip(&END_CELLS_BY_END)
            .filter(|(to, _)| to.is_some())
            .flat_map(|(_, cells)| cells)
            .chain(&FRAME_CELLS)
            .any(|name| has_error(reader, sheet, name))
    }

    /// Where the ends of connector `id` are glued, begin then end.
    pub(super) fn glue_of(&self, id: u32) -> [Option<Glued>; 2] {
        self.ends.get(&id).copied().unwrap_or_default()
    }

    /// The glue of connectors `ids` of page `page`, and the shapes it names looked up in `located` (one walk of the page for those not looked up yet).
    pub(crate) fn new(doc: &Document, page: u32, ids: &HashSet<u32>, located: &mut Located) -> Result<EndIndex, Problem> {
        let ends = doc.page(page).filter(|_| !ids.is_empty()).map_or_else(HashMap::new, |p| glue_rows(p.connects.iter(), ids));
        let shapes: Vec<u32> = ends.values().flatten().flatten().map(|glued| glued.to).collect();
        located.find(doc, page, shapes)?;
        Ok(EndIndex {
            ends,
            points: GluedPoints::new(MAX_CROSSING_POINT_ROWS),
            lines: HashMap::new(),
            per_inch: units_per_inch(doc, page),
            spacing: Spacing::of(&Reader::new(doc), page),
            page_lengths: PageLengths::of(&Reader::new(doc), page),
        })
    }

    /// Whether the route of connector `id` as it is now passes through a shape the connector is glued to: a leg goes into the box of the shape at an
    /// end, the legs on the boxes themselves held as [`route_clear::crosses`] holds them. A connector with no path of lines has no leg to cross, and one whose route has
    /// more than [`MAX_CROSSING_ROWS`] rows is held not to cross, unread.
    pub(crate) fn crosses(&mut self, reader: &Reader<'_>, located: &Located, id: u32) -> bool {
        let Some(at) = located.get(&id) else { return false };
        let sheet = SheetRef::Shape(at.clone());
        let Ok(Some(points)) = base_route_within(reader, &sheet, &reader.pose(&sheet), MAX_CROSSING_ROWS) else { return false };
        self.crosses_route(reader, located, at, id, &points)
    }

    /// [`EndIndex::crosses`] for the route `points` (corners in the frame of the connector's parent, the page for a connector on it, begin first) instead of the rows the
    /// connector holds: the route a fixed connector is followed to, whose ends are where the recalculation put them, is tested before its rows are
    /// written.
    pub(crate) fn crosses_route(&mut self, reader: &Reader<'_>, located: &Located, at: &ShapeRef, id: u32, points: &[P]) -> bool {
        let sheet = SheetRef::Shape(at.clone());
        let (begin, end) =
            ((reader.number(&sheet, "BeginX"), reader.number(&sheet, "BeginY")), (reader.number(&sheet, "EndX"), reader.number(&sheet, "EndY")));
        let (from, to) = self.end_facts(reader, located, at, id, begin, end);
        // An end at a point inside its box is looked at from the side it leaves by: the piece from the point to the side is the line's own, and no crossing.
        let seen = inner_point::from_sides(points, [from.side, to.side]);
        let [first, last] = [from.side.unwrap_or(begin), to.side.unwrap_or(end)];
        route_clear::crosses(&seen, first, from.dir, last, to.dir, from.quad.as_ref(), to.quad.as_ref())
    }

    /// What the try of connector `next` comes to. `old` reads the document as the command found it. A connector to route again (neither tested nor
    /// followed) is routed. A fixed route whose ends moved is **followed square**, unless it is set to reroute as needed or on crossover and the route it is followed to is folded
    /// or has a leg through a shape the connector is glued to: it is then routed again by its style, keeping its setting. One that cannot be followed (no end moved, both moved by
    /// one vector, a route that was not read) is only tested if it is set to be. `extra_points_left` is what is left to the edit of
    /// [`hand::MAX_EXTRA_POINTS`].
    pub(crate) fn fate(&mut self, reader: &Reader<'_>, located: &Located, old: &Reader<'_>, next: &ToRoute, extra_points_left: &mut usize) -> Fate {
        let Some(at) = located.get(&next.id) else { return Fate::Stays };
        if !next.check && next.was.is_none() {
            return Fate::Route;
        }
        match next.was.as_ref().and_then(|was| follow(reader, old, was, at, extra_points_left)) {
            Some(moved) if next.check && (moved.route.folded || self.crosses_route(reader, located, at, next.id, &moved.route.points)) => Fate::Route,
            Some(moved) => Fate::Square(moved),
            None if next.check && self.crosses(reader, located, next.id) => Fate::Route,
            None => Fate::Stays,
        }
    }

    /// What a route needs to know of the two ends of connector `id` (at `connector`), whose begin is at `begin` and end at `end`: the way each leaves and the box of the
    /// shape it is glued to (rule 7), from the glue read and the points read once.
    pub(crate) fn end_facts(
        &mut self,
        reader: &Reader<'_>,
        located: &Located,
        connector: &ShapeRef,
        id: u32,
        begin: P,
        end: P,
    ) -> (EndFacts, EndFacts) {
        let [first, last] = self.ends.get(&id).copied().unwrap_or_default();
        (self.facts(reader, located, connector, first, begin, end), self.facts(reader, located, connector, last, end, begin))
    }

    /// What the test or the route needs of an end at `at`, the other end being at `other` (both in the frame of the connector's parent, where its end cells are): the
    /// direction of the connection point it is glued to, through the shape's turns, flips and groups and snapped to an axis of that frame; an end glued to the whole of a shape
    /// (`ToPart` 3) leaves by the point of the shape it is at ([`exit_at_among`]); the box of the shape it is glued to, in the same frame; and, for a point that stands inside that box, where the route leaves the box for it. An end at a point of a
    /// connector or a line has the ways it may leave that line by, and no box. An end that a guide holds is a free end: a guide has no box to leave.
    fn facts(&mut self, reader: &Reader<'_>, located: &Located, connector: &ShapeRef, glued: Option<Glued>, at: P, other: P) -> EndFacts {
        let Some(glued) = glued else { return EndFacts::default() };
        let is_guide = |at: &&ShapeRef| reader.doc().shape(at).is_some_and(|shape| shape.kind == ShapeType::Guide);
        let Some(target) = located.get(&glued.to).filter(|at| !is_guide(at)) else { return EndFacts::default() };
        // The points and boxes of shapes are read on the page, so a connector in a group asks there, and takes the way out back into its own parent's frame.
        let in_group = connector.path.len() > 1;
        let on_page = |p: P| if in_group { reader.parent_to_page(connector, p) } else { p };
        let (page_at, page_other) = (on_page(at), on_page(other));
        let way = match glued.part {
            Some(part) if part >= TO_PART_BASE => {
                let index = part - TO_PART_BASE;
                let points = self.points.points(reader, glued.to, target);
                points.iter().find(|p| p.index == index).and_then(|p| point_way(reader, target, p, page_other))
            }
            Some(WHOLE_SHAPE) => exit_at_among(reader, target, self.points.for_whole(reader, glued.to, target), page_at, page_other),
            _ => None,
        };
        let dir = way.map(|w| w.dir);
        let dir = if in_group { dir.map(|way| way.in_frame(|v| reader.vector_from_page(connector, v))) } else { dir };
        let quad = reader.corners(target).map(|corner| reader.point_from_page(connector, corner));
        let side = dir.filter(|_| way.is_some_and(|w| w.inner)).and_then(|dir| inner_point::meet(&quad, at, dir));
        let has_points = offers_a_point(&reader.corners(target), self.points.for_whole(reader, glued.to, target));
        let is_whole = glued.part == Some(WHOLE_SHAPE);
        let only_at = if is_whole { self.only_at(reader, connector, (glued.to, target)) } else { None };
        // A shape of two dimensions that draws an open path is a line only for a point that no side of its box is the way out of.
        let is_on_line = dir.is_none() || reader.is_one_d(&SheetRef::Shape(target.clone()));
        let is_at_point = glued.part.is_some_and(|part| part >= TO_PART_BASE);
        let line = if is_at_point && is_on_line { self.line_end(reader, (glued.to, target), connector, at, dir) } else { None };
        EndFacts { dir, quad: line.is_none().then_some(quad), side, whole: is_whole, has_points, only_at, line }
    }

    /// The places of shape `id`, at `target`, that a way past other shapes may move an end of `connector` to, in the frame of the connector's parent, where the shape takes a line at its
    /// connection points only: the point of each side. `None` for any other shape, whose sides may all be left.
    fn only_at(&mut self, reader: &Reader<'_>, connector: &ShapeRef, (id, target): (u32, &ShapeRef)) -> Option<Vec<(P, Dir)>> {
        self.points.of(reader, id, target);
        if self.points.use_of(id) != PointUse::Only {
            return None;
        }
        let Some(in_box) = square_box(reader.corners(target)) else { return Some(Vec::new()) };
        let sides = one_on_each_side(reader, &Whole { id, at: target, in_box }, self.points.held(id));
        let in_frame = |(at, way): (P, Dir)| (reader.point_from_page(connector, at), way.in_frame(|v| reader.vector_from_page(connector, v)));
        Some(if connector.path.len() > 1 { sides.into_iter().map(in_frame).collect() } else { sides })
    }

    /// The end of `connector` at `at` as an end on the connector or the line `target`, whose point faces the way `own` or none; `None` for a shape that is neither.
    fn line_end(&mut self, reader: &Reader<'_>, (id, target): (u32, &ShapeRef), connector: &ShapeRef, at: P, own: Option<Dir>) -> Option<LineEnd> {
        let per_inch = self.per_inch;
        let path = self.lines.entry(id).or_insert_with(|| open_path(reader, target, per_inch)).as_ref()?;
        let pieces: Vec<Vec<P>> = path.pieces().iter().map(|piece| piece.iter().map(|p| reader.point_from_page(connector, *p)).collect()).collect();
        Some(LineEnd::new(&pieces, at, own, per_inch))
    }
}

/// Where each end of the connectors `ids` is glued, from one pass over `connects`, the `Connect` rows of a page: the first row on either cell of an end.
pub(super) fn glue_rows<'c>(connects: impl Iterator<Item = &'c Connect>, ids: &HashSet<u32>) -> HashMap<u32, [Option<Glued>; 2]> {
    let mut ends: HashMap<u32, [Option<Glued>; 2]> = HashMap::new();
    for c in connects {
        note_connect_read();
        if !ids.contains(&c.from_sheet) {
            continue;
        }
        let end = match c.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => 0,
            Some("EndX" | "EndY") => 1,
            _ => continue,
        };
        if let Some(slot @ None) = ends.entry(c.from_sheet).or_default().get_mut(end) {
            *slot = Some(Glued { to: c.to_sheet, part: c.to_part });
        }
    }
    ends
}

/// The path of the connector or the line at `at`: `None` for another shape, for a one-dimensional shape whose outline is closed (a wall, a block arrow) and is gone round as a box is, and for
/// a path of more than [`MAX_LINE_POINTS`] points.
fn open_path(reader: &Reader<'_>, at: &ShapeRef, per_inch: f64) -> Option<DrawnPath> {
    let path = takes_places(reader, at).then(|| DrawnPath::of(reader, at, per_inch)).flatten()?;
    let is_open = path.pieces().iter().any(|piece| piece.first() != piece.last());
    (is_open && path.pieces().iter().map(Vec::len).sum::<usize>() <= MAX_LINE_POINTS).then_some(path)
}

/// The route connector `at` had in `old` (the document as the command found it, where it was at `was`), **followed square** to where its ends are now: `None`
/// when both ends moved by one vector (the route goes with them, as its rows in the connector's frame already do, unless the ends stand at one place: that frame has no direction of
/// its own, and a move may turn it), when imported rows already give the
/// followed route (a route of one leg whose last row is `Width*1`, as a file's is: its rows run from the begin to the end however they move, and its formulas stay as they are) and
/// when the route it had is not a path read from at most [`MAX_CROSSING_ROWS`] rows (a curve that is not, a route of more), or has more points past [`MAX_HAND_POINTS`] than are left in
/// `extra_points_left`.
fn follow(reader: &Reader<'_>, old: &Reader<'_>, was: &ShapeRef, at: &ShapeRef, extra_points_left: &mut usize) -> Option<FixedMove> {
    let (sheet, old_sheet) = (SheetRef::Shape(at.clone()), SheetRef::Shape(was.clone()));
    let old_pose = old.pose(&old_sheet);
    let mut route = match base_route_within(old, &old_sheet, &old_pose, MAX_CROSSING_ROWS) {
        Ok(Some(route)) => route,
        Ok(None) if matches!(at.owner, diacraft_doc::Owner::Page(page) if path_style(reader, page, &sheet) == PathStyle::Curved) => {
            crate::draw::connectors::curved_route(old, &old_sheet, &old_pose)?
        }
        Ok(None) => return None,
        Err(_) => return None,
    };
    let native = crate::draw::label::native_text(reader, at, &sheet);
    let hand_bend = native && matches!(at.owner, diacraft_doc::Owner::Page(page) if path_style(reader, page, &sheet) == PathStyle::RightAngle);
    let (begin, end) =
        ((reader.number(&sheet, "BeginX"), reader.number(&sheet, "BeginY")), (reader.number(&sheet, "EndX"), reader.number(&sheet, "EndY")));
    // A genuinely single fixed leg stays one leg, even when its style is right-angle.
    if hand_bend
        && route.len() == 2
        && let Some(fraction) = hand::bend_fraction(old, was)
    {
        hand::restore_bend(&mut route, fraction);
    }
    *extra_points_left = extra_points_left.checked_sub(route.len().saturating_sub(MAX_HAND_POINTS))?;
    let followed = follow_ends(&route, begin, end)?;
    let pose = reader.pose(&sheet);
    if followed.carried && same_angle(old_pose.angle, pose.angle) {
        return None;
    }
    // The rows as they are now, in the frame the recalculation gave the connector: if they are the followed route already, nothing is written.
    let now = base_route_within(reader, &sheet, &pose, MAX_CROSSING_ROWS).ok().flatten();
    if followed.carried && now.is_none() {
        return None;
    }
    let same = now.is_some_and(|now| {
        now.len() == followed.points.len()
            && now.iter().zip(&followed.points).all(|(a, b)| (a.0 - b.0).abs() < SAME_ROUTE && (a.1 - b.1).abs() < SAME_ROUTE)
    });
    if same && (!native || followed.carried) {
        return None;
    }
    let bend_fraction = if hand_bend { hand::collapsed_fraction(&route, &followed.points) } else { None };
    Some(FixedMove { route: followed, same_rows: same, bend_fraction })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/reroute/end_index/tests.rs"]
mod tests;

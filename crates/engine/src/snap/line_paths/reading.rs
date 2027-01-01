//! What reads the lines of a page, one after the other, and what it has read.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, Document, SectionKey, ShapeRef, SheetRef};
use kurbo::{BezPath, ParamCurve as _, PathSeg, Point, Shape as _};

use crate::draw::Reader;
use crate::draw::connector_glue::{DrawnPath, held_lines};
use crate::draw::layers::Standing;
use crate::snap::extend::segment::along;
use crate::snap::geometry::{Budget, outline};
use crate::snap::index::{Item, P, Rect, draws_line};

/// Two curves that meet at less than this (the sine of half a degree) go on in one another.
const SMOOTH: f64 = 0.0087;

/// What reads the lines of a page, and what it has read.
pub(super) struct Reading<'a> {
    reader: Reader<'a>,
    k: f64,
    budget: Budget,
    /// The shapes whose layers hide them or let nothing snap to them.
    barred: HashSet<u32>,
    /// The shapes whose layers let no end glue to them.
    pub unglued: HashSet<u32>,
    /// Each line read, by the box round its path.
    pub found: Vec<Item>,
    /// The path of each, in paper inches on the page.
    pub paths: HashMap<u32, Vec<BezPath>>,
    /// The corners and the ends of the path of each.
    pub vertices: HashMap<u32, Vec<Point>>,
    /// The lines that each is held on by the formulas of line glue.
    pub holders: HashMap<u32, Vec<u32>>,
    /// Whether a line was left out for what it costs.
    pub cut: bool,
}

impl Reading<'_> {
    /// Reads nothing yet of page `page`, `k` being the drawing units to a paper inch.
    pub fn of(doc: &Document, page: u32, k: f64) -> Reading<'_> {
        let standing = crate::draw::layers::page_standing(doc, page).unwrap_or_default();
        let ids = |bars: fn(&Standing) -> bool| standing.iter().filter(|(_, st)| bars(st)).map(|(id, _)| *id).collect();
        Reading {
            reader: Reader::new(doc),
            k,
            budget: Budget::page(),
            barred: ids(|st| st.no_snap || st.hidden),
            unglued: ids(|st| st.no_glue),
            found: Vec::new(),
            paths: HashMap::new(),
            vertices: HashMap::new(),
            holders: HashMap::new(),
            cut: false,
        }
    }

    /// Reads the shape `id` at `at` when it is a line that shows and that its layers let others snap to. → whether it is.
    pub fn take(&mut self, id: u32, at: ShapeRef) -> bool {
        let sheet = SheetRef::Shape(at.clone());
        if self.barred.contains(&id) || !self.reader.is_one_d(&sheet) || !draws_line(&self.reader, &at) {
            return false;
        }
        let paths = self.path_of(&sheet, &at);
        let Some(around) = paths.iter().map(BezPath::bounding_box).reduce(|a, b| a.union(b)).filter(|b| b.is_finite()) else { return false };
        self.holders.entry(id).or_default().extend(held_lines(&self.reader, &at).into_iter().flatten());
        let bbox = Rect { x0: around.x0, y0: around.y0, x1: around.x1, y1: around.y1 };
        let corners = [(bbox.x0, bbox.y0), (bbox.x1, bbox.y0), (bbox.x1, bbox.y1), (bbox.x0, bbox.y1)];
        self.found.push(Item { id, corners, bbox, at, line: true, angle: 0.0, frame_angle: 0.0, path_box: None, path_cut: false });
        self.vertices.insert(id, paths.iter().flat_map(vertices_of).collect());
        self.paths.insert(id, paths);
        true
    }

    /// The path of the line at `at`, whose sheet is `sheet`: none for one that takes no snap, and for one that the budget cannot pay for.
    fn path_of(&mut self, sheet: &SheetRef, at: &ShapeRef) -> Vec<BezPath> {
        let first = SectionKey::new("Geometry", Some(0));
        let takes_snap = self.reader.addr_number(sheet, &CellAddr::in_section("Geometry", Some(0), "NoSnap")) == 0.0;
        if takes_snap && self.reader.is_routed(sheet) {
            if !self.budget.pay_for_route(self.reader.resolver().rows_held(sheet, &first).unwrap_or(0)) {
                self.cut = true;
                return Vec::new();
            }
            if let Some(route) = DrawnPath::routed(&self.reader, at) {
                return route.pieces().iter().map(|legs| straight(legs, self.k)).collect();
            }
        }
        let drawn = outline(&self.reader, at, self.k, &mut self.budget);
        self.cut |= drawn.too_big > 0;
        drawn.paths
    }
}

/// The straight legs from each of `points` to the next, points of the page in drawing units, in paper inches: `k` is the drawing units to one.
fn straight(points: &[P], k: f64) -> BezPath {
    let mut path = BezPath::new();
    for (i, p) in points.iter().enumerate() {
        let at = Point::new(p.0 / k, p.1 / k);
        if i == 0 { path.move_to(at) } else { path.line_to(at) }
    }
    path
}

/// The corners and the ends of `path`: where it begins, ends and lifts its pen, and each place where a straight piece meets another piece or where it turns. A place where one curve goes on in
/// another is none, as the pieces that an arc is put together from meet so.
pub(super) fn vertices_of(path: &BezPath) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    let mut last: Option<PathSeg> = None;
    for piece in path.segments() {
        if let Some(before) = last.filter(|before| before.end() != piece.start()) {
            out.push(before.end());
        }
        if !last.is_some_and(|before| goes_on(&before, &piece)) {
            out.push(piece.start());
        }
        last = Some(piece);
    }
    out.extend(last.map(|piece| piece.end()));
    out.dedup();
    out
}

/// Whether the curve `before` goes on in the curve `piece` with no corner between them.
fn goes_on(before: &PathSeg, piece: &PathSeg) -> bool {
    let curved = |piece: &PathSeg| !matches!(piece, PathSeg::Line(_));
    let ways = along(before, 1.0).zip(along(piece, 0.0));
    before.end() == piece.start()
        && curved(before)
        && curved(piece)
        && ways.is_some_and(|(into, out_of)| into.dot(out_of) > 0.0 && into.cross(out_of).abs() < SMOOTH)
}

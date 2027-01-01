//! The paths of a page's lines and connectors, which pull the end of another line as the outline of a shape does, and glue it and the end of a connector as that outline does (
//! `docs/commands/page.md`, "The end of a line at another line").
//!
//! A line has no box to line up with, so it is no target of the library's (`adapter/targets.rs`). Its path is read here, once for a page: the route of a connector of ours with its line jumps
//! left out, and for any other what its `Geometry` sections draw, but for one whose `NoSnap` is 1. **The reading is bounded** as that of the boxes round turned shapes is, by the budget of a
//! page and the shapes an index reads, and a question looks at the paths near the place alone.

mod reading;

use std::collections::{HashMap, HashSet};

use craft_snap::osnap;
use diacraft_doc::{Document, ShapeType};
use kurbo::{BezPath, PathEl, Point};

use self::reading::Reading;
use super::adapter::rank_of;
use super::index::{P, Rect, ShapeIndex};
use super::{
    Anchor, DEFAULT_ZOOM, Extras, Glue, Hit, MAX_TARGET_PIECES, Query, SnapMark, SnapPage, SnapSettings, Snapped, Subject, Target, Use, takes_zoom,
};
use crate::draw::Reader;
use crate::draw::connector_glue::SAME_POINT;
use crate::draw::inside::{self, Inside};

/// The most lines whose path a question looks at, the nearest by their boxes first: those of a busy page whose boxes lie over one another at a place.
const MAX_LINES: usize = 512;

/// What an entry of a table with its list is charged, in bytes.
const ENTRY: usize = 64;

/// The lines and the connectors of a page, each by the path it draws.
#[derive(Debug)]
pub(super) struct LinePaths {
    /// Each line by the box round its path.
    index: ShapeIndex,
    /// The path of each, in paper inches on the page.
    paths: HashMap<u32, Vec<BezPath>>,
    /// The corners and the ends of each path.
    vertices: HashMap<u32, Vec<Point>>,
    /// What each shape is glued to, or held on by the formulas of line glue.
    holders: HashMap<u32, Vec<u32>>,
    /// The shapes whose layers let no end glue to them.
    unglued: HashSet<u32>,
    /// Whether a line was left out for what it costs.
    cut: bool,
}

/// One way that a line takes an end: by the corners and the ends of its path or by the nearest place of it, within a strength in screen pixels, and whether the end is glued there.
#[derive(Clone, Copy, Debug)]
struct Way {
    target: Target,
    strength: u16,
    glues: bool,
}

/// What a question found: the nearest place of a path within reach, with the line it is of and how far off it is, and what was looked at.
#[derive(Debug, Default)]
struct Found {
    nearest: Option<(u32, Point, f64)>,
    examined: usize,
    visited: usize,
    pieces: usize,
    cut: bool,
}

impl LinePaths {
    /// Reads the lines of page `page`, those among its first `limit` shapes and the members of its groups that are targets, `k` being the drawing units to a paper inch.
    pub fn read(doc: &Document, page: u32, k: f64, limit: usize) -> LinePaths {
        let mut reading = Reading::of(doc, page, k);
        let mut parents = HashMap::new();
        if let Some((base, shapes)) = inside::list(doc, page, Inside::group_on(page)) {
            for (i, shape) in shapes.iter().enumerate().take(limit) {
                if shape.del || shape.kind == ShapeType::Guide {
                    continue;
                }
                let Some(at) = inside::place(page, &base, i) else { break };
                reading.take(shape.id, at);
            }
            let (read, taken) = (shapes.len().min(limit), reading.found.len());
            let members = super::members::walk(&Reader::new(doc), (page, &base), shapes, (read, taken, limit), &mut |id, at| reading.take(id, at));
            reading.cut |= members.cut || shapes.len() > limit;
            parents = members.parents;
        }
        let Reading { found, paths, vertices, mut holders, unglued, cut, .. } = reading;
        for end in doc.page(page).into_iter().flat_map(|on| on.connects.iter()) {
            holders.entry(end.from_sheet).or_default().push(end.to_sheet);
        }
        holders.retain(|_, on| !on.is_empty());
        LinePaths { index: ShapeIndex::holding(found, parents), paths, vertices, holders, unglued, cut }
    }

    /// The place of a path nearest `p` and within `reach` of it, in paper inches, a corner or an end of one where the way asks for vertices: of no line that moves with the shapes `moving`,
    /// nor of one that hangs on one of them. An end is glued to no corner and no end of a path so, and to no line whose layers forbid it.
    fn nearest(&self, way: Way, p: P, reach: f64, moving: &[u32]) -> Found {
        let window = Rect { x0: p.0, y0: p.1, x1: p.0, y1: p.1 }.grown(reach);
        let near = self.index.gather(&window, MAX_LINES, &|id| moving.contains(&id));
        let mut found = Found { examined: near.examined, visited: near.visited, cut: self.cut || near.cut, ..Found::default() };
        let place = Point::new(p.0, p.1);
        let takes = |id: u32| !(way.glues && self.unglued.contains(&id)) && !self.hangs_on(id, moving);
        for item in near.items.iter().filter(|item| takes(item.id)) {
            let (paths, vertices) = (self.paths.get(&item.id).into_iter().flatten(), self.vertices.get(&item.id).into_iter().flatten());
            found.pieces = found.pieces.saturating_add(paths.clone().map(|path| path.elements().len()).sum());
            if found.pieces > MAX_TARGET_PIECES {
                found.cut = true;
                return found;
            }
            let places: Vec<(Point, f64)> = if way.target == Target::Vertex {
                vertices.map(|at| (*at, at.distance(place))).collect()
            } else {
                let is_vertex = |at: Point| vertices.clone().any(|vertex| vertex.distance(at) <= SAME_POINT);
                paths.filter_map(|path| osnap::nearest(path, place)).filter(|(at, _)| !(way.glues && is_vertex(*at))).collect()
            };
            for (at, off) in places {
                if off <= reach && found.nearest.is_none_or(|(_, _, least)| off < least) {
                    found.nearest = Some((item.id, at, off));
                }
            }
        }
        found
    }

    /// Whether an end of the line `id` is glued to or held on one of `moving`, directly or through other lines: it goes with them.
    fn hangs_on(&self, id: u32, moving: &[u32]) -> bool {
        if moving.is_empty() {
            return false;
        }
        let (mut seen, mut next) = (HashSet::new(), vec![id]);
        while let Some(id) = next.pop() {
            for on in self.holders.get(&id).into_iter().flatten() {
                if moving.contains(on) {
                    return true;
                }
                if seen.insert(*on) {
                    next.push(*on);
                }
            }
        }
        false
    }

    /// About what the read holds in memory, in bytes: the index, the elements of the paths with the room a list keeps, and an entry of a table for each line and each end.
    pub fn held_bytes(&self) -> usize {
        let elements: usize = self.paths.values().flatten().map(|path| path.elements().len()).sum();
        let vertices: usize = self.vertices.values().map(Vec::len).sum();
        let ends: usize = self.holders.values().map(Vec::len).sum();
        let entries = self.paths.len().saturating_mul(2).saturating_add(self.holders.len()).saturating_add(ends).saturating_add(self.unglued.len());
        self.index
            .held_bytes()
            .saturating_add(elements.saturating_mul(2 * std::mem::size_of::<PathEl>()))
            .saturating_add(vertices.saturating_mul(2 * std::mem::size_of::<Point>()))
            .saturating_add(entries.saturating_mul(ENTRY))
    }
}

/// Pulls the end that `query` places to a line or a connector, in this order:
///
/// 1. to a corner or an end of a path within the strength of Points, while Shape vertices under Snap to is on: it is free there. The end of a connector goes there after 2, so that what glues
///    it to the path goes first;
/// 2. to the path within the strength of Geometry, while Shape geometry under Glue to is on and the end is one that may be glued ([`Use::Connect`]): it is glued there;
/// 3. the end of a line (`Extras::line_end`) to the path within the same strength, while Shape geometry under Snap to is on: it is free there.
///
/// `out`, what the page's other targets gave, stays where it holds a place that is stronger, or as strong and as near, and where it glues the end to a shape. A page that forbids snapping to
/// shapes still glues, as it does at the outline of a shape.
pub(super) fn pull(doc: &Document, page: &SnapPage, settings: &SnapSettings, query: &Query<'_>, extras: &Extras, out: &mut Snapped) {
    let Subject::Point(p) = query.subject else { return };
    let (snaps, connects) = (settings.snap && !page.inhibit, query.using == Use::Connect);
    let of_a_line = extras.line_end || extras.stroke_end;
    let glues = connects && settings.glue && settings.glue_geometry;
    let (points, geometry) = (settings.strength.points, settings.strength.geometry);
    let vertex = (snaps && settings.snap_vertices && (of_a_line || connects), Way { target: Target::Vertex, strength: points, glues: false });
    let glue = (glues, Way { target: Target::Outline, strength: geometry, glues: true });
    let path = (snaps && settings.snap_geometry && extras.line_end, Way { target: Target::Outline, strength: geometry, glues: false });
    let ways = if of_a_line { [vertex, glue, path] } else { [glue, vertex, path] };
    if !ways.iter().any(|(on, _)| *on) || !(p.0.is_finite() && p.1.is_finite()) {
        return;
    }
    // Asked for before anything else, so that a page made ready for the drag has it.
    let lines = page.line_paths(doc);
    let zoom = if takes_zoom(query.zoom) { query.zoom } else { DEFAULT_ZOOM };
    for (_, way) in ways.into_iter().filter(|(on, _)| *on) {
        let found = lines.nearest(way, p, f64::from(way.strength) / zoom, query.moving);
        out.examined = out.examined.saturating_add(found.examined);
        out.visited = out.visited.saturating_add(found.visited);
        out.pieces = out.pieces.saturating_add(found.pieces);
        out.truncated |= found.cut;
        if let Some((shape, at, off)) = found.nearest
            && !stands(out, way, off)
        {
            put(out, p, (way, shape, at));
            return;
        }
    }
}

/// Whether what `out` holds goes before a place that `way` found, `off` from the pointer: glue, but for that of an outline which is farther than a place that glues, and a place that is
/// stronger or as strong and as near.
fn stands(out: &Snapped, way: Way, off: f64) -> bool {
    let (rank, moved) = (rank_of(way.target), out.dx.hypot(out.dy));
    let is_before = |hit: &Hit| rank_of(hit.target) < rank || (rank_of(hit.target) == rank && moved <= off);
    let is_glued = out.glue.is_some_and(|glue| !(way.glues && matches!(glue, Glue::Outline { .. })));
    is_glued || out.hits.iter().filter(|hit| hit.is_place()).any(is_before)
}

/// Puts the place at `p` on the place `at` of the line `shape`, which `way` found, in place of what `out` holds.
fn put(out: &mut Snapped, p: P, (way, shape, at): (Way, u32, Point)) {
    let target = way.target;
    (out.dx, out.dy) = (at.x - p.0, at.y - p.1);
    out.hits = vec![Hit {
        target,
        axis: None,
        normal: None,
        line: at.x,
        at: Some((at.x, at.y)),
        anchor: Anchor::Point,
        shape: Some(shape),
        point: None,
        span: None,
        gap: None,
        extension: None,
    }];
    out.glue = way.glues.then_some(Glue::Outline { shape });
    out.holds.clear();
    // The stubs of the extension lines say where a line may be followed, wherever the end is.
    out.marks.retain(|mark| matches!(mark, SnapMark::Extension { hit: false, .. }));
    out.marks.push(SnapMark::Place { at: (at.x, at.y), target, shape: Some(shape), point: None, hit: true });
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/line_paths/tests.rs"]
mod tests;

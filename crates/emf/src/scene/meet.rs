//! Whether two fills can cover some of the same ground, so that a layer the fill does not meet costs no boolean.

use craft_geom::FillRule;
use kurbo::{BezPath, PathEl, Point, Rect, Shape as _};

use crate::limits::MAX_CUT_ELEMENTS;
use crate::scene::Budget;

/// The most pairs of edges looked at for one layer, and the most edges walked to place its figures: past either the two are taken to meet, and the
/// boolean says.
const MOST_STEPS: usize = 4_096;

/// An edge of a fill: the box of its control points and, when it is straight, its ends.
struct Edge {
    hull: Rect,
    straight: Option<(Point, Point)>,
}

/// The edges of a fill, the start of each of its figures, and the box that holds its edges.
struct Outline {
    edges: Vec<Edge>,
    starts: Vec<Point>,
    around: Rect,
}

/// Whether the fill `a` (by `ar`) and the fill `b` (by `br`) may cover some of the same ground. `false` only when no edge of one meets an edge of the
/// other and no figure of either starts inside the other, so that their intersection is empty. A curve is judged by its control points, so one that
/// only comes near counts, and a figure left open counts as meeting. Each edge, pair of edges and step of the winding is a look of the picture's
/// [`Budget`].
pub(super) fn meets(a: &BezPath, ar: FillRule, b: &BezPath, br: FillRule, budget: &mut Budget) -> bool {
    // Past the elements a boolean reads there is nothing to save: the boolean refuses at once.
    if a.elements().len().saturating_add(b.elements().len()) > MAX_CUT_ELEMENTS {
        return true;
    }
    let (Some(x), Some(y)) = (outline(a, budget), outline(b, budget)) else {
        return true;
    };
    if !touch(x.around, y.around) {
        return false;
    }
    let near: Vec<&Edge> = x.edges.iter().filter(|e| touch(e.hull, y.around)).collect();
    let other: Vec<&Edge> = y.edges.iter().filter(|e| touch(e.hull, x.around)).collect();
    let pairs = near.len().saturating_mul(other.len());
    if pairs > MOST_STEPS {
        return true;
    }
    budget.looks(pairs);
    if near.iter().any(|p| other.iter().any(|q| crosses(p, q))) {
        return true;
    }
    // No edges meet: each figure lies wholly inside the other fill or wholly outside it, and its start says which.
    let placed = x.starts.len().saturating_mul(y.edges.len()).saturating_add(y.starts.len().saturating_mul(x.edges.len()));
    if placed > MOST_STEPS {
        return true;
    }
    budget.looks(placed);
    x.starts.iter().any(|p| inside(b, br, *p)) || y.starts.iter().any(|p| inside(a, ar, *p))
}

/// The outline of `path`, or `None` when a figure is left open or a number is not finite, which is not judged here.
fn outline(path: &BezPath, budget: &mut Budget) -> Option<Outline> {
    let (mut edges, mut starts) = (Vec::new(), Vec::new());
    let (mut start, mut last) = (Point::ZERO, Point::ZERO);
    let mut around: Option<Rect> = None;
    budget.looks(path.elements().len());
    for el in path.elements() {
        let (to, hull, straight) = match *el {
            PathEl::MoveTo(p) => {
                if last != start {
                    return None;
                }
                (start, last) = (p, p);
                starts.push(p);
                continue;
            }
            PathEl::LineTo(p) => (p, Rect::from_points(last, p), Some((last, p))),
            PathEl::QuadTo(a, p) => (p, Rect::from_points(last, p).union_pt(a), None),
            PathEl::CurveTo(a, b, p) => (p, Rect::from_points(last, p).union_pt(a).union_pt(b), None),
            PathEl::ClosePath => (start, Rect::from_points(last, start), Some((last, start))),
        };
        if ![hull.x0, hull.y0, hull.x1, hull.y1].iter().all(|v| v.is_finite()) {
            return None;
        }
        around = Some(around.map_or(hull, |r| r.union(hull)));
        edges.push(Edge { hull, straight });
        last = to;
    }
    (last == start).then_some(Outline { edges, starts, around: around.unwrap_or_default() })
}

/// Whether two boxes share a point, a side or a corner included.
fn touch(a: Rect, b: Rect) -> bool {
    a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1
}

/// Whether two edges may share a point. Two straight ones do when neither lies wholly to one side of the other's line, a touch included.
fn crosses(p: &Edge, q: &Edge) -> bool {
    if !touch(p.hull, q.hull) {
        return false;
    }
    let corners = |r: Rect| [(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y1), (r.x0, r.y1)].map(Point::from);
    match (p.straight, q.straight) {
        (Some((a, b)), Some((c, d))) => !one_side(a, b, [c, d]) && !one_side(c, d, [a, b]),
        (Some((a, b)), None) => !one_side(a, b, corners(q.hull)),
        (None, Some((c, d))) => !one_side(c, d, corners(p.hull)),
        (None, None) => true,
    }
}

/// Whether all of `points` lie strictly on one side of the line through `a` and `b`.
fn one_side<const N: usize>(a: Point, b: Point, points: [Point; N]) -> bool {
    let way = b - a;
    let sides = points.map(|p| way.cross(p - a));
    sides.iter().all(|s| *s > 0.0) || sides.iter().all(|s| *s < 0.0)
}

fn inside(path: &BezPath, rule: FillRule, at: Point) -> bool {
    let winding = path.winding(at);
    match rule {
        FillRule::EvenOdd => winding % 2 != 0,
        FillRule::NonZero => winding != 0,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/scene/meet/tests.rs"]
mod tests;

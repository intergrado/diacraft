//! The curves of one `Geometry` section on the page, as the page draws them: what a click is measured against where a section holds a curve.
//!
//! The pointer meets the very Béziers that the renderer strokes and fills, not straight pieces of them, so it is as near the drawn line at any zoom.

use std::ops::Range;

use diacraft_geom::{even_odd_contains, is_closed};
use kurbo::{BezPath, Line, ParamCurve, ParamCurveNearest, PathEl, PathSeg, Point, Rect, Shape};

use super::paths::SectionPath;
use crate::edit::geom::P;

/// How closely the nearest point of a curve is looked for, in the curve's parameter.
const ACCURACY: f64 = 1.0e-9;

/// The curves of one `Geometry` section on the page, in inches. Its paths are closed and filled as the page's are.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Curve {
    /// Each run of the section as the page strokes it, one path each.
    runs: Vec<BezPath>,
    /// The ring that the page fills, `None` where it fills nothing of the section.
    ring: Option<BezPath>,
    /// The places in [`Item::outline`](super::Item::outline) of the paths that these curves stand for.
    paths: Range<usize>,
    /// Whether the inside of a run is met only where the run comes back to where it began, as a body of a shape of one dimension is.
    bodies_only: bool,
    /// Whether the page paints anything of the section.
    painted: bool,
    /// The box that holds every run and the ring.
    bounds: Rect,
}

impl Curve {
    /// The section `section`, read in the shape's own frame, on the page: `up` takes a point of that frame to the page. `None` for a section with no run of a number.
    pub(super) fn on_page(section: &SectionPath, up: impl Fn(P) -> P) -> Option<Curve> {
        let runs: Vec<BezPath> = runs_of(&section.stroke, &up);
        let ring = section.ring.as_ref().map(|ring| closed(&mapped(ring, &up))).filter(BezPath::is_finite);
        let bounds = runs.iter().chain(ring.as_ref()).map(Shape::bounding_box).reduce(|a, b| a.union(b))?;
        Some(Curve { runs, ring, paths: section.paths.clone(), bodies_only: false, painted: section.painted, bounds })
    }

    /// Takes the fill from the section: nothing of its inside is met (a connector's line).
    pub(super) fn unfill(&mut self) {
        self.ring = None;
    }

    /// Meets the inside of the closed runs alone, as of a shape of one dimension.
    pub(super) fn only_bodies(&mut self) {
        self.bodies_only = true;
    }

    /// Meets the inside of every run, whatever the section's fill says: a picture and a cell of a table are met whole.
    pub(super) fn fill_whole(&mut self) {
        if self.ring.is_some() {
            return;
        }
        let mut ring = BezPath::new();
        for run in &self.runs {
            ring.extend(run.elements().iter().copied());
        }
        self.ring = Some(closed(&ring));
    }

    /// Whether these curves stand for the path at `at` of the outline.
    pub(super) fn covers(&self, at: usize) -> bool {
        self.paths.contains(&at)
    }

    /// The place on these curves nearest `p` in paper inches, and its distance from `p`: the nearest point of any piece that gives finite numbers.
    pub(crate) fn nearest(&self, p: P) -> Option<(f64, P)> {
        if !(p.0.is_finite() && p.1.is_finite()) {
            return None;
        }
        let to = Point::new(p.0, p.1);
        let mut best: Option<(f64, P)> = None;
        for piece in self.runs.iter().flat_map(BezPath::segments) {
            let near = piece.nearest(to, ACCURACY);
            if !near.distance_sq.is_finite() {
                continue;
            }
            let at = piece.eval(near.t);
            let place = (at.x, at.y);
            if !(place.0.is_finite() && place.1.is_finite()) {
                continue;
            }
            let distance = near.distance_sq.sqrt();
            if distance.is_finite() && best.is_none_or(|(least, _)| distance < least) {
                best = Some((distance, place));
            }
        }
        best
    }

    /// The parts of these curves that meet the box from `lo` to `hi` in paper inches, flattened to `tolerance` in paper inches: pieces of at least two points, at most `most` points in all.
    pub(crate) fn flattened_within(&self, tolerance: f64, clip: (P, P), most: usize) -> Vec<Vec<P>> {
        let (lo, hi) = clip;
        if !(tolerance.is_finite() && tolerance > 0.0 && most >= 2 && lo.0 <= hi.0 && lo.1 <= hi.1) {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut left = most;
        for run in &self.runs {
            if left < 2 {
                break;
            }
            let bounds = run.bounding_box();
            if bounds.x1 < lo.0 || bounds.x0 > hi.0 || bounds.y1 < lo.1 || bounds.y0 > hi.1 {
                continue;
            }
            flatten_run(run, tolerance, clip, &mut left, &mut out);
        }
        out
    }

    pub(super) fn is_filled(&self) -> bool {
        self.ring.is_some()
    }

    pub(super) fn is_painted(&self) -> bool {
        self.painted
    }

    /// The box that holds the curves, lower left and upper right.
    pub(super) fn bounds(&self) -> (P, P) {
        ((self.bounds.x0, self.bounds.y0), (self.bounds.x1, self.bounds.y1))
    }

    /// Whether `p` is within `tol` of a run as it is stroked. `closed` adds the straight piece from where each run ends to where it began.
    pub(super) fn near(&self, p: P, tol: f64, closed: bool) -> bool {
        let p = Point::new(p.0, p.1);
        if !(p.is_finite() && tol.is_finite()) || clear_of((self.bounds.origin(), Point::new(self.bounds.x1, self.bounds.y1)), p, tol) {
            return false;
        }
        self.runs.iter().any(|run| {
            run.segments().any(|piece| is_near(piece, p, tol)) || (closed && chord(run).is_some_and(|chord| is_near(PathSeg::Line(chord), p, tol)))
        })
    }

    /// Whether `p` is inside what the page fills of the section: inside a run, closed by a straight piece where it does not close, or inside the ring.
    pub(super) fn inside(&self, p: P) -> bool {
        let Some(ring) = &self.ring else { return false };
        let p = Point::new(p.0, p.1);
        if self.bodies_only {
            return self.runs.iter().any(|run| comes_back(run) && encloses(run, p));
        }
        self.runs.iter().any(|run| encloses(run, p)) || even_odd_contains(ring, p)
    }

    /// Whether `p` is inside a run closed by a straight piece, filled or not: what a drop on the shape and a glued end go by.
    pub(super) fn encloses(&self, p: P) -> bool {
        let p = Point::new(p.0, p.1);
        self.runs.iter().any(|run| encloses(run, p))
    }

    /// Whether a click at `p` with `tol` inches of reach meets the section: on a run, or inside what is filled.
    pub(super) fn takes(&self, p: P, tol: f64) -> bool {
        self.near(p, tol, false) || self.inside(p)
    }
}

/// The pieces of `run` inside `clip`, flattened to `tolerance`, added to `out` until `left` points are spent.
fn flatten_run(run: &BezPath, tolerance: f64, clip: (P, P), left: &mut usize, out: &mut Vec<Vec<P>>) {
    let mut current: Vec<P> = Vec::new();
    let (mut pen, mut start) = (None::<Point>, None::<Point>);
    kurbo::flatten(run.elements().iter().copied(), tolerance, |el| match el {
        PathEl::MoveTo(p) => {
            finish(&mut current, out);
            pen = Some(p);
            start = Some(p);
        }
        PathEl::LineTo(p) => {
            if let Some(from) = pen {
                add_segment(&mut current, left, out, clip, (from.x, from.y), (p.x, p.y));
            }
            pen = Some(p);
        }
        PathEl::ClosePath => {
            if let (Some(from), Some(to)) = (pen, start) {
                add_segment(&mut current, left, out, clip, (from.x, from.y), (to.x, to.y));
            }
            pen = None;
        }
        _ => {}
    });
    finish(&mut current, out);
}

/// One straight piece of a flattened run, cut to `clip`, added to the piece under way or to `out`.
fn add_segment(current: &mut Vec<P>, left: &mut usize, out: &mut Vec<Vec<P>>, clip: (P, P), a: P, b: P) {
    let Some((first, last)) = clip_piece(clip, a, b) else {
        finish(current, out);
        return;
    };
    if *left == 0 {
        return;
    }
    let joins = current.last().is_some_and(|end| (end.0 - first.0).abs() <= 1.0e-12 && (end.1 - first.1).abs() <= 1.0e-12);
    if !joins {
        finish(current, out);
        if *left < 2 {
            return;
        }
        current.push(first);
        *left -= 1;
    }
    if current.last() != Some(&last) {
        if *left == 0 {
            finish(current, out);
            return;
        }
        current.push(last);
        *left -= 1;
    }
}

/// Ends the piece under way: it joins `out` when it has at least two points.
fn finish(current: &mut Vec<P>, out: &mut Vec<Vec<P>>) {
    if current.len() >= 2 {
        out.push(std::mem::take(current));
    } else {
        current.clear();
    }
}

/// The part of the line from `a` to `b` that lies in the box from `lo` to `hi`, lower left and upper right.
fn clip_piece((lo, hi): (P, P), a: P, b: P) -> Option<(P, P)> {
    if !(a.0.is_finite() && a.1.is_finite() && b.0.is_finite() && b.1.is_finite() && lo.0 <= hi.0 && lo.1 <= hi.1) {
        return None;
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (start, step, least, most) in [(a.0, dx, lo.0, hi.0), (a.1, dy, lo.1, hi.1)] {
        if step == 0.0 {
            if start < least || start > most {
                return None;
            }
            continue;
        }
        let (near, far) = ((least - start) / step, (most - start) / step);
        let (near, far) = if near <= far { (near, far) } else { (far, near) };
        if near > from {
            from = near;
        }
        if far < to {
            to = far;
        }
        if from > to {
            return None;
        }
    }
    let at = |t: f64| (a.0 + dx * t, a.1 + dy * t);
    Some(if from <= 0.0 && to >= 1.0 { (a, b) } else { (at(from), at(to)) })
}

/// The runs of `stroke`, each a path of its own, on the page. A move that draws nothing and a run with a point that is no number are left out.
fn runs_of(stroke: &BezPath, up: &impl Fn(P) -> P) -> Vec<BezPath> {
    let mut runs = Vec::new();
    let mut run = BezPath::new();
    for element in mapped(stroke, up).elements() {
        if matches!(element, PathEl::MoveTo(_)) {
            runs.push(std::mem::take(&mut run));
        }
        run.push(*element);
    }
    runs.push(run);
    runs.retain(|run| run.elements().len() > 1 && run.is_finite());
    runs
}

/// `path` with every point taken through `up`, which moves, turns, flips and scales: a Bézier so mapped is the mapped curve.
fn mapped(path: &BezPath, up: &impl Fn(P) -> P) -> BezPath {
    let to = |point: Point| {
        let at = up((point.x, point.y));
        Point::new(at.0, at.1)
    };
    let mut out = BezPath::new();
    for element in path.elements() {
        out.push(match *element {
            PathEl::MoveTo(a) => PathEl::MoveTo(to(a)),
            PathEl::LineTo(a) => PathEl::LineTo(to(a)),
            PathEl::QuadTo(a, b) => PathEl::QuadTo(to(a), to(b)),
            PathEl::CurveTo(a, b, c) => PathEl::CurveTo(to(a), to(b), to(c)),
            PathEl::ClosePath => PathEl::ClosePath,
        });
    }
    out
}

/// `path` with every run closed. The crossings of a ray are counted right only on closed runs: on an open one a ray level with an end meets one of the two pieces there and not the other.
fn closed(path: &BezPath) -> BezPath {
    let mut out = BezPath::new();
    let mut open = false;
    for element in path.elements() {
        if open && matches!(element, PathEl::MoveTo(_)) {
            out.close_path();
        }
        out.push(*element);
        open = !matches!(element, PathEl::ClosePath);
    }
    if open {
        out.close_path();
    }
    out
}

/// The straight piece from where `run` ends to where it began, for a run that no `ClosePath` closes.
fn chord(run: &BezPath) -> Option<Line> {
    let Some(PathEl::MoveTo(start)) = run.elements().first() else { return None };
    let end = run.elements().last()?.end_point()?;
    Some(Line::new(end, *start))
}

/// Whether `run` ends where it began.
fn comes_back(run: &BezPath) -> bool {
    chord(run).is_none_or(|chord| is_closed(chord.p1, chord.p0))
}

/// Whether `p` is inside `run` closed by a straight piece from its end to its start, by the even-odd rule.
fn encloses(run: &BezPath, p: Point) -> bool {
    even_odd_contains(run, p) != chord(run).is_some_and(|chord| crosses(chord, p))
}

/// Whether the ray from `p` to the left meets `line`, by the rule that `kurbo` counts a path's crossings by: the lower end of a piece is on it, the upper one is not.
fn crosses(line: Line, p: Point) -> bool {
    let (a, b) = (line.p0, line.p1);
    (a.y > p.y) != (b.y > p.y) && (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x <= p.x
}

/// Whether `p` is within `tol` of the curve `piece`. A curve lies within the box of its control points, so one whose box is clear of `p` is passed over without a search.
fn is_near(piece: PathSeg, p: Point, tol: f64) -> bool {
    !clear_of(control_box(piece), p, tol) && piece.nearest(p, ACCURACY).distance_sq <= tol * tol
}

/// The place on the line through `points`, in paper inches, nearest `p` and within `reach` of it: `None` when there is none.
pub(crate) fn nearest_on_polyline(points: &[P], p: P, reach: f64) -> Option<P> {
    let mut best: Option<(f64, P)> = None;
    for w in points.windows(2) {
        let (Some(&a), Some(&b)) = (w.first(), w.get(1)) else { continue };
        let ab = (b.0 - a.0, b.1 - a.1);
        let squared = ab.0 * ab.0 + ab.1 * ab.1;
        let t = if squared > 0.0 && squared.is_finite() { (((p.0 - a.0) * ab.0 + (p.1 - a.1) * ab.1) / squared).clamp(0.0, 1.0) } else { 0.0 };
        let q = (a.0 + ab.0 * t, a.1 + ab.1 * t);
        let d = (q.0 - p.0).hypot(q.1 - p.1);
        if d.is_finite() && best.is_none_or(|(least, _)| d < least) {
            best = Some((d, q));
        }
    }
    best.filter(|(d, _)| *d <= reach).map(|(_, q)| q)
}

/// The box of the control points of `piece`, lower left and upper right.
fn control_box(piece: PathSeg) -> (Point, Point) {
    let points = match piece {
        PathSeg::Line(line) => [line.p0, line.p0, line.p1, line.p1],
        PathSeg::Quad(quad) => [quad.p0, quad.p1, quad.p1, quad.p2],
        PathSeg::Cubic(cubic) => [cubic.p0, cubic.p1, cubic.p2, cubic.p3],
    };
    points.iter().fold((points[0], points[0]), |(lo, hi), p| (Point::new(lo.x.min(p.x), lo.y.min(p.y)), Point::new(hi.x.max(p.x), hi.y.max(p.y))))
}

/// Whether `p` is farther than `tol` from every point of the box from `lo` to `hi` along one of the two ways: then it is farther than `tol` from all of it.
fn clear_of((lo, hi): (Point, Point), p: Point, tol: f64) -> bool {
    past(lo.x, hi.x, p.x, tol) || past(lo.y, hi.y, p.y, tol)
}

/// Whether `at` is farther than `tol` outside the stretch from `lo` to `hi`, along one way of the page.
fn past(lo: f64, hi: f64, at: f64, tol: f64) -> bool {
    at < lo - tol || at > hi + tol
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/scene/curve/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/edit/scene/curve/kani_proofs.rs"]
mod kani_proofs;

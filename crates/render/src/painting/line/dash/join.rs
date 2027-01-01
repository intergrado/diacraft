//! The round joins of an offset path.

use kurbo::{Arc, BezPath, PathEl, Point};

use super::piece::Piece;

/// The zero length below which two points are one, as [`super::offset_path`] takes it.
const NO_LENGTH: f64 = 1.0e-9;

/// The arc of a round join about `corner`, from `from` to `to`, when the join lies on the outer side of the corner of `first` and `second`; `None` on the inner side, at a straight run, or where the two pieces are not both lines.
pub(super) fn round_join(first: &Piece, second: &Piece, corner: Point, d: f64, tolerance: f64) -> Option<Piece> {
    let (Piece::Line { a: a0, b: b0 }, Piece::Line { a: a1, b: b1 }) = (first, second) else {
        return None;
    };
    let (u0, u1) = (*b0 - *a0, *b1 - *a1);
    let turn = u0.cross(u1);
    let scale = u0.hypot() * u1.hypot();
    if !scale.is_finite() || scale <= 0.0 || turn.abs() < 1.0e-9 * scale || d * turn >= 0.0 {
        return None;
    }
    let (from, to) = (first.end(), second.start());
    let els = arc_els(from, to, corner, d.abs(), tolerance)?;
    Some(Piece::Curve { start: from, end: to, els })
}

/// The cubic elements of the arc of `radius` about `centre` from `from` to `to`, or `None` where the arc is too small to draw.
fn arc_els(from: Point, to: Point, centre: Point, radius: f64, tolerance: f64) -> Option<Vec<PathEl>> {
    if !(radius.is_finite() && radius > 0.0 && tolerance.is_finite() && tolerance > 0.0) {
        return None;
    }
    let (v0, v1) = (from - centre, to - centre);
    if !(v0.hypot() > NO_LENGTH && v1.hypot() > NO_LENGTH) {
        return None;
    }
    let sweep = v0.cross(v1).atan2(v0.dot(v1));
    if !(sweep.is_finite() && sweep.abs() > 1.0e-9) {
        return None;
    }
    let start = v0.y.atan2(v0.x);
    let mut els: Vec<PathEl> = Arc::new(centre, (radius, radius), start, sweep, 0.0).append_iter(tolerance).collect();
    if let Some(PathEl::CurveTo(_, _, p)) = els.last_mut() {
        *p = to;
    }
    (!els.is_empty()).then_some(els)
}

/// The joins between segments and the open subpaths of `path`, counted for the work of a compound line with round joins and round ends.
pub(super) fn path_counts(path: &BezPath) -> (u64, u64) {
    let elements = path.elements();
    let mut corners = 0_u64;
    let mut open = 0_u64;
    let mut start: Option<usize> = None;
    for (k, el) in elements.iter().enumerate() {
        if matches!(el, PathEl::MoveTo(_))
            && let Some(from) = start.replace(k)
            && let Some(subpath) = elements.get(from..k)
        {
            count_subpath(subpath, &mut corners, &mut open);
        }
    }
    if let Some(from) = start
        && let Some(subpath) = elements.get(from..elements.len())
    {
        count_subpath(subpath, &mut corners, &mut open);
    }
    (corners, open)
}

/// Adds the joins between the segments of one subpath to `corners`, and one to `open` when the subpath is open.
fn count_subpath(subpath: &[PathEl], corners: &mut u64, open: &mut u64) {
    let (count, closed) = subpath_counts(subpath);
    *corners = corners.saturating_add(count);
    if !closed && subpath.len() > 1 {
        *open = open.saturating_add(1);
    }
}

/// The joins between the segments of one subpath and whether it is closed.
fn subpath_counts(elements: &[PathEl]) -> (u64, bool) {
    let mut first = None;
    let mut last = Point::ZERO;
    let mut segments = 0_u64;
    let mut closed = false;
    for el in elements {
        match *el {
            PathEl::MoveTo(p) => {
                if first.is_none() {
                    first = Some(p);
                }
                last = p;
            }
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => {
                last = p;
                segments = segments.saturating_add(1);
            }
            PathEl::ClosePath => closed = true,
        }
    }
    if !closed && segments > 1 && first.is_some_and(|p| (last - p).hypot() <= NO_LENGTH) {
        closed = true;
    }
    let joins = if closed { segments } else { segments.saturating_sub(1) };
    (joins, closed)
}

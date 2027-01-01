//! Which part of a long dashed line the writer lays out: a line of more dashes than the renderer draws, of which only a part lies
//! in the picture, is cut to that part, its dashes kept in step; one of more than that inside the picture is drawn solid, as the renderer
//! draws it. The cost of a line then follows the picture and not the line.

use diacraft_render::limits::MAX_DASHES;
use kurbo::{ParamCurve, ParamCurveArclen, PathEl, PathSeg, Point, Rect};

use crate::target::dashes::figures;

/// How close a length along a line is measured, in twips.
const ACCURACY: f64 = 0.1;

/// How often a curve may be halved to find where it lies in the picture, and how many parts of one curve may be looked at.
const MOST_HALVINGS: u32 = 48;
const MOST_PARTS: u32 = 4_096;

/// A stretch of a figure inside the picture: the elements to dash, and the offset its pattern starts at.
pub(crate) struct Run {
    pub(crate) figure: Vec<PathEl>,
    pub(crate) offset: f64,
}

/// What of a dashed line is laid out.
pub(crate) enum Reach {
    /// The whole line, as it is.
    Whole,
    /// Only the runs that lie in the picture.
    Runs(Vec<Run>),
    /// The picture holds more dashes than the renderer draws: the line is solid.
    Solid,
}

/// What of the line `els` (twips), dashed by `pattern` (an even number of entries) from `offset`, is laid out for the picture `view`. A line
/// of at most [`MAX_DASHES`] marks and gaps is laid out whole, so its bytes are those of the line.
pub(crate) fn reach(els: &[PathEl], pattern: &[f64], offset: f64, view: Rect) -> Reach {
    let period: f64 = pattern.iter().sum();
    if !(period.is_finite() && period > 0.0) {
        return Reach::Whole;
    }
    // A pattern of more than `u32::MAX` entries is past any limit.
    let each_period = f64::from(u32::try_from(pattern.len()).unwrap_or(u32::MAX));
    let entries = |length: f64| length / period * each_period;
    let total: f64 = figures(els).flat_map(|f| kurbo::segments(f.iter().copied())).map(|s| s.arclen(ACCURACY)).sum();
    if entries(total) <= MAX_DASHES {
        return Reach::Whole;
    }
    let (mut runs, mut shown) = (Vec::<Run>::new(), 0.0);
    for figure in figures(els) {
        // How far along the figure the segment begins, and whether the last run ends there.
        let (mut along, mut open) = (0.0, false);
        for seg in kurbo::segments(figure.iter().copied()) {
            let mut ends_at_the_end = false;
            for (t0, t1) in parts_inside(seg, view) {
                let part = seg.subsegment(t0..t1);
                shown += part.arclen(ACCURACY);
                if entries(shown) > MAX_DASHES {
                    return Reach::Solid;
                }
                let joins = open && t0 == 0.0;
                if let Some(last) = runs.last_mut().filter(|_| joins) {
                    last.figure.push(element(part));
                } else {
                    let before = if t0 > 0.0 { seg.subsegment(0.0..t0).arclen(ACCURACY) } else { 0.0 };
                    let figure = vec![PathEl::MoveTo(part.start()), element(part)];
                    runs.push(Run { figure, offset: (offset + along + before).rem_euclid(period) });
                }
                open = false;
                ends_at_the_end = t1 >= 1.0;
            }
            open = ends_at_the_end;
            along += seg.arclen(ACCURACY);
        }
    }
    Reach::Runs(runs)
}

/// The parts of `seg`'s parameter that lie in `view`, in order: a line's exactly, a curve's by halving it until a part is outside or an
/// eighth of the picture's size, its neighbours joined.
fn parts_inside(seg: PathSeg, view: Rect) -> Vec<(f64, f64)> {
    if let PathSeg::Line(line) = seg {
        return line_inside(line.p0, line.p1, view).into_iter().collect();
    }
    let mut parts: Vec<(f64, f64)> = Vec::new();
    let mut waiting = vec![(0.0, 1.0, 0_u32)];
    let mut looked = 0_u32;
    while let Some((t0, t1, depth)) = waiting.pop() {
        looked += 1;
        let hull = hull_of(seg.subsegment(t0..t1));
        if !hull.overlaps(view) {
            continue;
        }
        let small = hull.width() <= view.width() / 8.0 && hull.height() <= view.height() / 8.0;
        if small || depth >= MOST_HALVINGS || looked >= MOST_PARTS {
            match parts.last_mut() {
                Some(last) if last.1 >= t0 => last.1 = t1,
                _ => parts.push((t0, t1)),
            }
        } else {
            let middle = 0.5 * (t0 + t1);
            // The first half is looked at first: the last pushed.
            waiting.push((middle, t1, depth + 1));
            waiting.push((t0, middle, depth + 1));
        }
    }
    parts
}

/// The parameters at which the line from `a` to `b` is inside `view`, if it is for any length (Liang and Barsky).
fn line_inside(a: Point, b: Point, view: Rect) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    for (from, way, least, most) in [(a.x, b.x - a.x, view.x0, view.x1), (a.y, b.y - a.y, view.y0, view.y1)] {
        if way == 0.0 {
            if from < least || from > most {
                return None;
            }
            continue;
        }
        let (s, e) = ((least - from) / way, (most - from) / way);
        (lo, hi) = (lo.max(s.min(e)), hi.min(s.max(e)));
    }
    (lo < hi).then_some((lo, hi))
}

/// The box of the points that shape a segment, which holds it.
fn hull_of(seg: PathSeg) -> Rect {
    match seg {
        PathSeg::Line(l) => Rect::from_points(l.p0, l.p1),
        PathSeg::Quad(q) => Rect::from_points(q.p0, q.p1).union_pt(q.p2),
        PathSeg::Cubic(c) => Rect::from_points(c.p0, c.p1).union_pt(c.p2).union_pt(c.p3),
    }
}

/// The element that draws `seg` from where the one before it ends.
fn element(seg: PathSeg) -> PathEl {
    match seg {
        PathSeg::Line(l) => PathEl::LineTo(l.p1),
        PathSeg::Quad(q) => PathEl::QuadTo(q.p1, q.p2),
        PathSeg::Cubic(c) => PathEl::CurveTo(c.p1, c.p2, c.p3),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/target/reach/tests.rs"]
mod tests;

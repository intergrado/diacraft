//! The lines of a stroke's path as its ends see them, and the cuts that shorten a shaft under its marks.
//!
//! A subpath is a line of its own, but **a line jump drawn as a gap lifts the pen and is still part of the way of its line**: on a line whose jumps
//! are gaps, the pieces a gap leaves are one line, with its marks at its begin and at its end and nowhere between (`BeginArrow`, `EndArrow`). The
//! gap is held as a stretch that is not drawn, so that the length of a cut and the corners of a line are measured over it.

use kurbo::{BezPath, Line, ParamCurve, ParamCurveArclen, PathSeg, Vec2};

use super::{subpaths, tangent};

/// The cosine of the turn at a joint past which the joint is a corner: 15 degrees.
const CORNER_COS: f64 = 0.965_925_826_289_068_3;

/// The shortest way across a gap, in paper inches: two pieces that meet are no gap. A segment shorter than this says no direction either, as the
/// rounding of its points would.
const SHORTEST: f64 = 1.0e-6;

/// The longest jog, in paper inches: a line that goes aside for no longer than this and then goes on its way has no corner there. A jog of up to five hundredths of a millimetre is not seen, and the
/// rounding of the points in a file takes one away or makes one. **The limit stands half a hundredth above the five**: the points of a path that is read from a file are whole hundredths apart, so a
/// jog of five would sit on a limit of five, and the last digit of the arithmetic would make a corner of it at one place of the page and none at another. No jog on that grid is as long as this.
const JOG: f64 = 0.055 / 25.4;

/// The cosine of the widest angle between a gap and the pieces beside it, for the pieces to go on along the gap: a quarter of a degree.
const ALONG: f64 = 0.999_99;

/// One segment of a line: drawn, or the way across a gap.
#[derive(Clone, Copy, Debug)]
pub(in crate::painting::line) struct Stretch {
    pub seg: PathSeg,
    /// The pen is lifted over it: it is part of the line and nothing of it is drawn.
    pub lifted: bool,
}

/// What a cut from an end does when it reaches the last corner before it: a solid mark on an opaque line covers the corner with the shaft
/// whole, and a hollow mark, a see-through line or a custom end shows it with the shaft stopping there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum CornerCut {
    /// The shaft is not cut at this end and runs on to the vertex.
    Whole,
    /// The shaft ends at the corner.
    Corner,
}

impl Stretch {
    fn drawn(seg: PathSeg) -> Stretch {
        Stretch { seg, lifted: false }
    }
}

/// The lines of `path`: its subpaths, and where `jump_gaps` says that the line's jumps are gaps, the subpaths that go on from one another across a
/// gap as one.
pub(in crate::painting::line) fn lines(path: &BezPath, jump_gaps: bool) -> Vec<Vec<Stretch>> {
    let mut out: Vec<Vec<Stretch>> = Vec::new();
    for piece in subpaths(path) {
        let way = out.last().filter(|_| jump_gaps).and_then(|line| way_across(line, &piece));
        match (way, out.last_mut()) {
            (Some(seg), Some(line)) => {
                line.push(Stretch { seg, lifted: true });
                line.extend(piece.into_iter().map(Stretch::drawn));
            }
            _ => out.push(piece.into_iter().map(Stretch::drawn).collect()),
        }
    }
    out
}

/// The way across the gap from the end of `line` to the start of `piece`, when `piece` goes on along the way `line` ends on, which is what a jump
/// drawn as a gap leaves. Pieces that turn, go back or lie beside one another are lines of their own. The walk back from the end of `line` stops
/// at its first segment with a direction, and a gap has one, so that no piece is walked twice.
fn way_across(line: &[Stretch], piece: &[PathSeg]) -> Option<PathSeg> {
    let (from, to) = (line.last()?.seg.end(), piece.first()?.start());
    let length = from.distance(to);
    if length.is_nan() || length <= SHORTEST {
        return None;
    }
    let along = (to - from) / length;
    let before = line.iter().rev().find_map(|stretch| direction(&stretch.seg, false));
    let after = piece.iter().find_map(|seg| direction(seg, true));
    let goes_on = |side: Option<Vec2>| side.is_none_or(|way| way.dot(along) >= ALONG);
    ((before.is_some() || after.is_some()) && goes_on(before) && goes_on(after)).then(|| PathSeg::Line(Line::new(from, to)))
}

/// The direction of a segment at its start or its end, `None` for a segment too short to say one.
fn direction(seg: &PathSeg, at_start: bool) -> Option<Vec2> {
    if seg.start().distance(seg.end()) > SHORTEST { tangent(seg, at_start) } else { None }
}

/// The segments of a line, gaps among them: what its ends, and the direction there, are read from.
pub(in crate::painting::line) fn segments(line: &[Stretch]) -> Vec<PathSeg> {
    line.iter().map(|stretch| stretch.seg).collect()
}

/// Adds the drawn stretches of one line to `path`, lifting the pen over its gaps.
pub(super) fn push_line(path: &mut BezPath, line: &[Stretch]) {
    let mut lifted = true;
    for stretch in line {
        if stretch.lifted {
            lifted = true;
            continue;
        }
        if lifted {
            path.move_to(stretch.seg.start());
            lifted = false;
        }
        match stretch.seg {
            PathSeg::Line(l) => path.line_to(l.p1),
            PathSeg::Quad(q) => path.quad_to(q.p1, q.p2),
            PathSeg::Cubic(c) => path.curve_to(c.p1, c.p2, c.p3),
        }
    }
}

/// One piece of a path: the unit directions at its start and its end, and its length, or `None` for a segment that is a point.
fn path_piece(seg: &PathSeg) -> Option<(Vec2, Vec2, f64)> {
    Some((tangent(seg, true)?, tangent(seg, false)?, seg.arclen(1.0e-6)))
}

/// The distance from an end of `line` to its first corner, a joint where the direction turns by more than 15 degrees and does not turn back within a [`JOG`], when that distance is less than
/// `limit`; `from_start` walks from the start and otherwise from the end. A segment that is a point joins nothing.
fn corner_at(line: &[Stretch], from_start: bool, limit: f64) -> Option<f64> {
    let mut distance = 0.0;
    let mut inward: Option<Vec2> = None;
    // Where the line turned aside, and its way there, until it is known whether it goes on that way.
    let mut aside: Option<(f64, Vec2)> = None;
    for step in 0..line.len() {
        let at = if from_start { step } else { line.len() - 1 - step };
        let Some(stretch) = line.get(at) else { continue };
        let Some((start, end, length)) = path_piece(&stretch.seg) else { continue };
        let (near, far) = if from_start { (start, end) } else { (end, start) };
        if let Some(dir) = inward.filter(|_| aside.is_none()) {
            if distance >= limit {
                return None;
            }
            if dir.dot(near) < CORNER_COS {
                aside = Some((distance, dir));
            }
        }
        if let Some((at, dir)) = aside {
            if distance - at > JOG {
                return Some(at);
            }
            if dir.dot(near) >= CORNER_COS {
                aside = None;
            }
        }
        distance += length;
        inward = Some(far);
    }
    aside.map(|(at, _)| at)
}

/// `line` with `distance` cut off its end (nothing is left when the cut passes the other end). A cut never goes past the last
/// corner before it: the shaft stays whole when `corner` says so, and otherwise ends at the corner, however short the pieces beyond it are.
pub(super) fn trim_end(mut line: Vec<Stretch>, mut distance: f64, corner: CornerCut) -> Vec<Stretch> {
    if distance > 0.0
        && let Some(at) = corner_at(&line, false, distance)
    {
        match corner {
            CornerCut::Whole => return line,
            CornerCut::Corner => distance = at,
        }
    }
    while distance > 0.0 {
        let Some(last) = line.pop() else {
            break;
        };
        let length = last.seg.arclen(1.0e-6);
        if length <= distance {
            distance -= length;
            continue;
        }
        let t = last.seg.inv_arclen(length - distance, 1.0e-6);
        line.push(Stretch { seg: last.seg.subsegment(0.0..t), ..last });
        break;
    }
    line
}

/// `line` with `distance` cut off its start, under the same corner rule as [`trim_end`].
pub(super) fn trim_start(line: Vec<Stretch>, mut distance: f64, corner: CornerCut) -> Vec<Stretch> {
    if distance > 0.0
        && let Some(at) = corner_at(&line, true, distance)
    {
        match corner {
            CornerCut::Whole => return line,
            CornerCut::Corner => distance = at,
        }
    }
    let mut iter = line.into_iter();
    let mut out = Vec::new();
    for stretch in iter.by_ref() {
        if distance <= 0.0 {
            out.push(stretch);
            break;
        }
        let length = stretch.seg.arclen(1.0e-6);
        if length <= distance {
            distance -= length;
            continue;
        }
        let t = stretch.seg.inv_arclen(distance, 1.0e-6);
        out.push(Stretch { seg: stretch.seg.subsegment(t..1.0), ..stretch });
        break;
    }
    out.extend(iter);
    out
}

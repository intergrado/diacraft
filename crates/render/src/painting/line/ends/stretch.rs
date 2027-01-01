//! The lines of a stroke's path as its ends see them, and the cuts that shorten a shaft under its marks.
//!
//! A subpath is a line of its own, but **a line jump drawn as a gap lifts the pen and is still part of the way of its line**: on a line whose jumps
//! are gaps, the pieces a gap leaves are one line, with its marks at its begin and at its end and nowhere between (`BeginArrow`, `EndArrow`). The
//! gap is held as a stretch that is not drawn, so that the length of a cut and the corners of a line are measured over it.

use kurbo::{BezPath, Line, ParamCurve, ParamCurveArclen, PathSeg, Point, Vec2};

use super::{subpaths, tangent};

/// The cosine of the turn at a joint past which the joint is a corner: 15 degrees.
const CORNER_COS: f64 = 0.965_925_826_289_068_3;

/// The shortest way across a gap, in paper inches: two pieces that meet are no gap. A segment shorter than this says no direction either, as the
/// rounding of its points would.
const SHORTEST: f64 = 1.0e-6;

/// The longest jog, in paper inches: a line that goes aside for no longer than this and then goes on its way has no corner there. A jog of up to five hundredths of a millimetre is not seen, and the
/// rounding of the points in a file takes one away or makes one. **The limit stands half a hundredth above the five**: the points of a path that is read from a file are whole hundredths apart, so a
/// jog of five would sit on a limit of five, and the last digit of the arithmetic would make a corner of it at one place of the page and none at another. No jog on that grid is as long as this.
pub(super) const JOG: f64 = 0.055 / 25.4;

/// The cosine of the widest angle between a gap and the pieces beside it, for the pieces to go on along the gap: a quarter of a degree.
const ALONG: f64 = 0.999_99;

/// One segment of a line: drawn, or the way across a gap.
#[derive(Clone, Copy, Debug)]
pub(in crate::painting::line) struct Stretch {
    pub seg: PathSeg,
    /// The pen is lifted over it: it is part of the line and nothing of it is drawn.
    pub lifted: bool,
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
pub(super) fn corner_at(line: &[Stretch], from_start: bool, limit: f64) -> Option<f64> {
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

/// What one end of `line` (`from_start`: its begin) cuts off when it asks for `distance`. It looks at its own part of the line alone, from its tip to the first corner, and cuts nothing where that
/// part is no longer than `distance`: the part is then drawn whole, to the tip, through the figure.
fn cut_of_the_part(line: &[Stretch], from_start: bool, distance: f64) -> f64 {
    if distance <= 0.0 || corner_at(line, from_start, distance + SHORTEST).is_some() {
        return 0.0;
    }
    // With no corner nearer than that the part is at least as long, or it is the whole line.
    if length_of(line) <= distance + SHORTEST { 0.0 } else { distance }
}

/// The length of a line along it, its gaps with it.
fn length_of(line: &[Stretch]) -> f64 {
    line.iter().map(|stretch| stretch.seg.arclen(1.0e-6)).sum()
}

/// The stretch of `line` and the place in it that a cut of `distance` from one end reaches (`from_start`: from its begin); `None` when the line is
/// no longer than `distance`, so that the cut reaches its other end. A distance of none is the tip.
fn cut_at(line: &[Stretch], from_start: bool, mut distance: f64) -> Option<(usize, f64)> {
    if distance <= 0.0 {
        let at = if from_start { 0 } else { line.len().checked_sub(1)? };
        return line.get(at).map(|_| (at, if from_start { 0.0 } else { 1.0 }));
    }
    let len = line.len();
    for step in 0..len {
        let at = if from_start { step } else { len - 1 - step };
        let Some(stretch) = line.get(at) else { continue };
        let length = stretch.seg.arclen(1.0e-6);
        if length < distance {
            distance -= length;
            continue;
        }
        if length == distance {
            if from_start {
                let next = at.checked_add(1)?;
                return line.get(next).map(|_| (next, 0.0));
            }
            let prev = at.checked_sub(1)?;
            return line.get(prev).map(|_| (prev, 1.0));
        }
        let along = if from_start { distance } else { length - distance };
        return Some((at, stretch.seg.inv_arclen(along, 1.0e-6)));
    }
    None
}

/// The point of `line` that a cut of `distance` along it from one end reaches (`from_start`: from its begin): the tip for a distance of none, and the
/// other end when the line is no longer than `distance`.
pub(super) fn point_before(line: &[Stretch], from_start: bool, distance: f64) -> Option<Point> {
    if distance <= 0.0 {
        return if from_start { line.first() } else { line.last() }.map(|stretch| if from_start { stretch.seg.start() } else { stretch.seg.end() });
    }
    if let Some((at, t)) = cut_at(line, from_start, distance) {
        return line.get(at).map(|stretch| stretch.seg.eval(t));
    }
    if from_start { line.last() } else { line.first() }.map(|stretch| if from_start { stretch.seg.end() } else { stretch.seg.start() })
}

/// `line` with `distance` cut off its end.
fn trim_end(line: Vec<Stretch>, distance: f64) -> Vec<Stretch> {
    if distance <= 0.0 {
        return line;
    }
    let Some((at, t)) = cut_at(&line, false, distance) else {
        return Vec::new();
    };
    let mut kept = line;
    kept.truncate(at.saturating_add(1));
    if t < 1.0
        && let Some(last) = kept.last_mut()
    {
        let held = *last;
        *last = Stretch { seg: held.seg.subsegment(0.0..t), ..held };
    }
    kept
}

/// `line` with `distance` cut off its start.
fn trim_start(line: Vec<Stretch>, distance: f64) -> Vec<Stretch> {
    if distance <= 0.0 {
        return line;
    }
    let Some((at, t)) = cut_at(&line, true, distance) else {
        return Vec::new();
    };
    if t <= 0.0 {
        return line.into_iter().skip(at).collect();
    }
    let mut kept = Vec::new();
    if let Some(stretch) = line.get(at) {
        kept.push(Stretch { seg: stretch.seg.subsegment(t..1.0), ..*stretch });
    }
    kept.extend(line.into_iter().skip(at.saturating_add(1)));
    kept
}

/// What the two ends leave of `line`. Each has taken its own length from its end of it ([`cut_of_the_part`], 0 for an end that cuts nothing), and the piece from one stop to the other is
/// drawn, also where the two stops have passed one another.
fn between(line: Vec<Stretch>, from_begin: f64, from_end: f64) -> Vec<Stretch> {
    if from_begin <= 0.0 && from_end <= 0.0 {
        return line;
    }
    // Both stops as distances from the begin.
    let length = length_of(&line);
    let end_stop = length - from_end;
    let kept = trim_end(line, length - from_begin.max(end_stop));
    trim_start(kept, from_begin.min(end_stop))
}

/// What the ends leave of `line`, each asking for its distance from its tip, 0 for an end that asks for nothing. In a drawing of an OpenDocument file (`along_the_path`) both are cut back along
/// the path, over corners and pieces, and nothing is left of a line shorter than the two. In any other drawing each end looks at its own part of the line alone.
pub(super) fn cut_shaft(line: Vec<Stretch>, from_begin: f64, from_end: f64, along_the_path: bool) -> Vec<Stretch> {
    if along_the_path {
        return trim_start(trim_end(line, from_end), from_begin);
    }
    let (from_begin, from_end) = (cut_of_the_part(&line, true, from_begin), cut_of_the_part(&line, false, from_end));
    between(line, from_begin, from_end)
}

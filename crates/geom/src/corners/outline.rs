//! A subpath that holds a curve: its sides, the corners between them, and the outline with those corners rounded.
//!
//! A straight segment is a side by itself. The cubics of one arc are one side together: they run on into each other in one direction and with one bend. Where the direction runs on and the bend
//! does not, as between the two arcs of a wave, two sides meet with no corner.

use std::f64::consts::TAU;

use kurbo::{Arc, BezPath, CubicBez, Line, ParamCurve as _, PathEl, PathSeg, Point, QuadBez, Vec2};

use super::arm::{Arm, bend_at, length_to, number};
use super::sides::Sides;
use super::touching::{Bend, Searches, share};
use super::{Corner, NO_LENGTH, corner};
use crate::is_closed;

/// A corner beside a curve that turns by less than this, in radians, stays (10 degrees): one of 9 degrees was read to stay at every radius, and where the bound lies was not read.
const FLAT: f64 = 10.0 * std::f64::consts::PI / 180.0;

/// Two sides fold back on each other when the path turns by a half turn this nearly, in radians. The point between them opens by their bends alone.
const FOLDED: f64 = 1.0e-3;

/// Two curves run on into each other when their directions differ by no more than this, in radians, and their bends by no more than this share of the larger one.
const RUNS_ON: (f64, f64) = (1.0e-3, 0.02);

/// A bend this small over the length of a curve, in radians, is none.
const NO_BEND: f64 = 1.0e-6;

/// The most corners of one path whose circle is searched for by halves; the others beside a curve that bends tighter than the radius stay sharp.
const SEARCHES: usize = 1_000;

/// How far a cubic may stand off the arc it stands for, as a share of its radius.
const ARC_PART: f64 = 1.0e-9;

/// Two places this close, in the units of the path, are one.
const MEETS: f64 = 1.0e-9;

/// What stands where a segment follows the one before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Joint {
    /// The start of an open path.
    End,
    /// The segment goes on with the curve before it.
    Same,
    /// Another side begins with no corner, or with one too flat to round.
    Smooth,
    /// Two straight sides meet.
    Straight,
    /// A corner beside a curve, and how far the path turns there, in radians: positive to the left.
    Turn(f64),
}

/// A rounded corner of an outline, and where its arc leaves the segment before it and meets the one after it: the number of the segment and how far along it, from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cut {
    corner: Corner,
    before: (usize, f64),
    after: (usize, f64),
}

/// A part of an outline with its corners rounded, for a caller that draws the sides in a way of its own.
#[derive(Clone, Copy, Debug)]
pub enum Stretch {
    /// What the corners leave of the side of this number: from where to where, each a share of the side and the point there.
    Side {
        side: usize,
        from: (f64, Point),
        to: (f64, Point),
    },
    Corner(Corner),
}

/// A corner that a rounding cuts away: where the arc leaves the side before it, the corner, where the arc meets the side after it, and how far the arc stands off the corner.
#[derive(Clone, Copy, Debug)]
pub struct CutCorner {
    pub before: Point,
    pub corner: Point,
    pub after: Point,
    pub depth: f64,
}

/// The segments of a subpath, none without a length, and whether it comes back to its start.
pub(super) struct Outline {
    segments: Vec<PathSeg>,
    closed: bool,
}

impl Outline {
    /// The point this far along the segment `i`.
    fn point(&self, i: usize, along: f64) -> Point {
        self.segments.get(i).map_or(Point::ZERO, |segment| segment.eval(along))
    }

    /// The segments that a corner takes something of.
    fn taken(&self, cut: &Cut) -> impl Iterator<Item = usize> + '_ {
        let (first, last, count) = (cut.before.0, cut.after.0, self.segments.len());
        (0..count).map(move |k| (first + k) % count).scan(false, move |done, k| {
            let now = !*done;
            *done |= k == last;
            now.then_some(k)
        })
    }

    /// The segments of a subpath. The line that a `ClosePath` draws is one of them, unless the two ends meet already (within the tolerance that an outline is closed by). `None` for a run that is
    /// no subpath: one that goes on after its `ClosePath`, or has a point that is not a number.
    pub(super) fn of(run: &[PathEl]) -> Option<Outline> {
        let (PathEl::MoveTo(start), rest) = run.split_first()? else { return None };
        if !run.iter().all(PathEl::is_finite) {
            return None;
        }
        let (mut pen, mut closes) = (*start, false);
        let mut segments = Vec::with_capacity(rest.len());
        for (i, el) in rest.iter().enumerate() {
            let segment = match *el {
                PathEl::LineTo(to) => PathSeg::Line(Line::new(pen, to)),
                PathEl::QuadTo(c, to) => PathSeg::Quad(QuadBez::new(pen, c, to)),
                PathEl::CurveTo(a, b, to) => PathSeg::Cubic(CubicBez::new(pen, a, b, to)),
                PathEl::ClosePath if i + 1 == rest.len() => {
                    closes = true;
                    if is_closed(*start, pen) {
                        break;
                    }
                    PathSeg::Line(Line::new(pen, *start))
                }
                PathEl::ClosePath | PathEl::MoveTo(_) => return None,
            };
            if has_length(&segment) {
                segments.push(segment);
            }
            pen = segment.end();
        }
        Some(Outline { segments, closed: closes || is_closed(*start, pen) })
    }

    /// The segment before `i` on the way round, or `None` before the start of an open path.
    fn before(&self, i: usize) -> Option<usize> {
        i.checked_sub(1).or_else(|| self.closed.then(|| self.segments.len().saturating_sub(1)))
    }

    /// The segment after `i` on the way round; the first one after the last.
    fn after(&self, i: usize) -> usize {
        if i + 1 < self.segments.len() { i + 1 } else { 0 }
    }

    fn joint(&self, i: usize, cubics: &[CubicBez], lengths: &[f64]) -> Joint {
        let Some(earlier) = self.before(i) else { return Joint::End };
        let straight = |i: usize| matches!(self.segments.get(i), Some(PathSeg::Line(_)));
        if straight(earlier) && straight(i) {
            return Joint::Straight;
        }
        let beside_a_line = straight(earlier) || straight(i);
        let (Some(one), Some(next)) = (cubics.get(earlier), cubics.get(i)) else { return Joint::End };
        let (arriving, leaving) = (direction([one.p3, one.p2, one.p1, one.p0]) * -1.0, direction([next.p0, next.p1, next.p2, next.p3]));
        let turn = arriving.cross(leaving).atan2(arriving.dot(leaving));
        if (FLAT..=std::f64::consts::PI - FOLDED).contains(&turn.abs()) {
            return Joint::Turn(turn);
        }
        let short = lengths.get(earlier).copied().unwrap_or(0.0).min(lengths.get(i).copied().unwrap_or(0.0));
        let (Some(a), Some(b)) = (bend_at(one, 1.0), bend_at(next, 0.0)) else {
            return if turn.abs() < RUNS_ON.0 && !beside_a_line { Joint::Same } else { Joint::Smooth };
        };
        let differ = |a: f64, b: f64| (a - b).abs() > RUNS_ON.1 * a.abs().max(b.abs()) + NO_BEND / short;
        if turn.abs() > FLAT {
            // The path turns to the side on which it leaves: seen from the corner the side before it bends the other way round.
            return if differ(-a, b) { Joint::Turn(turn.abs().copysign(-a - b)) } else { Joint::Smooth };
        }
        if beside_a_line || turn.abs() > RUNS_ON.0 || differ(a, b) { Joint::Smooth } else { Joint::Same }
    }

    /// The rounded corner at the start of each segment, for a `Rounding` of `radius`: that of the first is the closing corner.
    fn corners(&self, radius: f64) -> Vec<Option<Cut>> {
        let count = self.segments.len();
        let cubics: Vec<CubicBez> = self.segments.iter().map(cubic_of).collect();
        let lengths: Vec<f64> = self
            .segments
            .iter()
            .zip(&cubics)
            .map(|(s, c)| if let PathSeg::Line(l) = s { (l.p1 - l.p0).hypot() } else { length_to(c, 1.0) })
            .collect();
        let joints: Vec<Joint> = (0..count).map(|i| self.joint(i, &cubics, &lengths)).collect();
        let sides = Sides::of(&joints, &lengths);
        let mut searches = Searches(SEARCHES);
        let mut out = Vec::with_capacity(count);
        for (i, joint) in joints.iter().enumerate() {
            out.push(match *joint {
                Joint::Straight => self.between_lines(i, radius),
                Joint::Turn(turn) => self.beside_a_curve(i, (turn, radius), (&cubics, &lengths, &sides), &mut searches),
                Joint::End | Joint::Same | Joint::Smooth => None,
            });
        }
        out
    }

    fn between_lines(&self, i: usize, radius: f64) -> Option<Cut> {
        let earlier = self.before(i)?;
        let (Some(PathSeg::Line(one)), Some(PathSeg::Line(next))) = (self.segments.get(earlier), self.segments.get(i)) else { return None };
        let corner = corner(&[one.p0, one.p1, next.p1], 1, radius)?;
        let along = |at: Point, line: &Line| at.distance(line.p0) / line.p1.distance(line.p0);
        Some(Cut { corner, before: (earlier, along(corner.a, one)), after: (i, along(corner.b, next)) })
    }

    fn beside_a_curve(
        &self,
        i: usize,
        (turn, radius): (f64, f64),
        (cubics, lengths, sides): (&[CubicBez], &[f64], &Sides),
        searches: &mut Searches,
    ) -> Option<Cut> {
        let earlier = self.before(i)?;
        let (long_before, count_before) = sides.of_segment(earlier)?;
        let (long_after, count_after) = sides.of_segment(i)?;
        let most = share(long_before, long_after);
        let corner_at = cubics.get(i)?.p0;
        let arrives_at = cubics.get(earlier)?.p3;
        // Each side from the corner on: the one before it is walked backward.
        let from = |c: &CubicBez, origin: Point| {
            let at = |p: Point| (p - origin).to_point();
            CubicBez::new(at(c.p0), at(c.p1), at(c.p2), at(c.p3))
        };
        let back = std::iter::successors(Some(earlier), |i| self.before(*i)).take(count_before);
        let on = std::iter::successors(Some(i), |i| Some(self.after(*i))).take(count_after);
        let backward = back.filter_map(|i| {
            let c = from(cubics.get(i)?, arrives_at);
            Some((CubicBez::new(c.p3, c.p2, c.p1, c.p0), *lengths.get(i)?))
        });
        let forward = on.filter_map(|i| Some((from(cubics.get(i)?, corner_at), *lengths.get(i)?)));
        let left = turn > 0.0;
        let bend = Bend { before: Arm::new(backward, !left, most), after: Arm::new(forward, left, most), turn, most };
        let touch = bend.touch(radius, searches)?;
        let count = self.segments.len();
        let before = (earlier + count).saturating_sub(touch.before.piece) % count;
        let after = (i + touch.after.piece) % count;
        let (before, after) = ((before, 1.0 - touch.before.along), (after, touch.after.along));
        let at = |(segment, along): (usize, f64)| self.segments.get(segment).map(|s| s.eval(along));
        let corner =
            Corner { a: at(before)?, b: at(after)?, center: corner_at + touch.center, radius: touch.radius, turn: touch.turn, left, controls: None };
        Some(Cut { corner, before, after })
    }

    /// The outline with its corners rounded to `radius`; `None` when none is, so that it is drawn as it was built.
    pub(super) fn rounded(&self, radius: f64) -> Option<BezPath> {
        let count = self.segments.len();
        let cuts = self.corners(radius);
        if cuts.iter().all(Option::is_none) {
            return None;
        }
        let kept = self.kept(&cuts);
        let cut = |i: usize| cuts.get(i).copied().flatten();
        // The path starts where it did, unless a corner took that place: a curve may run on over the start of a closed path.
        let start_is_there = cut(0).is_some() || (kept.first()?.0 <= 0.0 && kept.first()?.1 > 0.0 && (!self.closed || kept.last()?.1 >= 1.0));
        let first = if start_is_there { 0 } else { cuts.iter().position(Option::is_some)? };
        let mut out = BezPath::new();
        let mut pen = cut(first).map_or(self.segments.get(first)?.start(), |c| c.corner.a);
        out.move_to(pen);
        for k in 0..count {
            let i = (first + k) % count;
            if let Some(Cut { corner, .. }) = cut(i) {
                if pen.distance(corner.a) > MEETS {
                    out.line_to(corner.a);
                }
                corner.draw(&mut out);
                pen = corner.b;
            }
            let (from, to) = *kept.get(i)?;
            let segment = self.segments.get(i)?;
            pen = match segment {
                // The line back to the start is the close itself.
                PathSeg::Line(line) if self.closed && k + 1 == count => line.p1,
                PathSeg::Line(line) => {
                    let end = cut(self.after(i)).map_or(line.p1, |c| c.corner.a);
                    out.line_to(end);
                    end
                }
                _ if to <= from => pen,
                _ => {
                    let part = if from <= 0.0 && to >= 1.0 { *segment } else { segment.subsegment(from..to) };
                    match part {
                        PathSeg::Line(line) => out.line_to(line.p1),
                        PathSeg::Quad(quad) => out.quad_to(quad.p1, quad.p2),
                        PathSeg::Cubic(cubic) => out.curve_to(cubic.p1, cubic.p2, cubic.p3),
                    }
                    part.end()
                }
            };
        }
        if self.closed {
            out.close_path();
        }
        Some(out)
    }

    /// The part of each curve that its corners leave, from where to where along it.
    fn kept(&self, cuts: &[Option<Cut>]) -> Vec<(f64, f64)> {
        let mut kept = vec![(0.0_f64, 1.0_f64); self.segments.len()];
        for (i, cut) in cuts.iter().enumerate() {
            let (Some(cut), Some(earlier)) = (cut, self.before(i)) else { continue };
            let mut at = earlier;
            while at != cut.before.0 {
                if let Some(part) = kept.get_mut(at) {
                    part.1 = 0.0;
                }
                let Some(next) = self.before(at) else { break };
                at = next;
            }
            if let Some(part) = kept.get_mut(cut.before.0) {
                part.1 = part.1.min(cut.before.1);
            }
            let mut at = i;
            while at != cut.after.0 {
                if let Some(part) = kept.get_mut(at) {
                    part.0 = 1.0;
                }
                at = self.after(at);
            }
            if let Some(part) = kept.get_mut(cut.after.0) {
                part.0 = part.0.max(cut.after.1);
            }
        }
        kept
    }
}

/// The segments that stand for the arc `arc` from one point to another where the corners of an outline are looked for ([`stretches`]): cubics as close to it as a billionth of its radius, at most 33
/// for a whole turn however large it is. `None` for an arc whose numbers are not finite: no corner can be found beside it.
#[must_use]
pub fn arc_segments(from: Point, to: Point, arc: &Arc) -> Option<Vec<PathSeg>> {
    let radius = arc.radii.x.abs().max(arc.radii.y.abs());
    let finite = from.is_finite()
        && to.is_finite()
        && arc.center.is_finite()
        && radius.is_finite()
        && arc.start_angle.is_finite()
        && arc.x_rotation.is_finite();
    if !(finite && radius > 0.0 && arc.sweep_angle.abs() <= TAU) {
        return None;
    }
    let mut ends = Vec::new();
    arc.to_cubic_beziers(radius * ARC_PART, |a, b, end| ends.push((a, b, end)));
    let count = ends.len();
    let mut pen = from;
    let mut out = Vec::with_capacity(count);
    for (i, (a, b, end)) in ends.into_iter().enumerate() {
        let end = if i + 1 == count { to } else { end };
        out.push(PathSeg::Cubic(CubicBez::new(pen, a, b, end)));
        pen = end;
    }
    Some(out)
}

/// The corners of `path`, of each of its subpaths, that a rounding of `radius` cuts away ([`round`](super::round)).
#[must_use]
pub fn cut_corners(path: &BezPath, radius: f64) -> Vec<CutCorner> {
    let mut out = Vec::new();
    for run in path.elements().chunk_by(|_, next| !matches!(next, PathEl::MoveTo(_))) {
        let Some(outline) = Outline::of(run) else { continue };
        for (cut, segment) in outline.corners(radius).into_iter().zip(&outline.segments) {
            if let Some(Cut { corner: arc, .. }) = cut {
                let corner = segment.start();
                out.push(CutCorner { before: arc.a, corner, after: arc.b, depth: corner.distance(arc.center) - arc.radius });
            }
        }
    }
    out
}

/// The stretches of an outline with its corners rounded to `radius`: each side, then the corner it runs into, and the closing corner last. `pieces` are its segments in order, each with the number of
/// the side that it draws; the numbers rise. A corner that would take something of a side that `stays` is no corner. `None` when no corner is rounded.
#[must_use]
pub fn stretches(pieces: Vec<(usize, PathSeg)>, closed: bool, radius: f64, stays: impl Fn(usize) -> bool) -> Option<Vec<Stretch>> {
    let (sides, segments): (Vec<usize>, Vec<PathSeg>) = pieces.into_iter().filter(|(_, segment)| has_length(segment)).unzip();
    let outline = Outline { segments, closed };
    let mut cuts = outline.corners(radius);
    for cut in &mut cuts {
        *cut = cut.filter(|cut| !outline.taken(cut).any(|segment| sides.get(segment).is_some_and(|side| stays(*side))));
    }
    if cuts.iter().all(Option::is_none) {
        return None;
    }
    let kept = outline.kept(&cuts);
    let is_left = |i: &usize| kept.get(*i).is_some_and(|(from, to)| from < to);
    let mut out = Vec::with_capacity(sides.len().saturating_mul(2));
    let mut first = 0;
    for (i, side) in sides.iter().enumerate() {
        if sides.get(i + 1) == Some(side) {
            continue;
        }
        // The segments from `first` to `i` draw this side.
        let count = number(i + 1 - first);
        let place = |segment: usize, along: f64| ((number(segment - first) + along) / count, outline.point(segment, along));
        if let (Some(low), Some(high)) = ((first..=i).find(is_left), (first..=i).rev().find(is_left)) {
            let (from, to) = (kept.get(low)?.0, kept.get(high)?.1);
            out.push(Stretch::Side { side: *side, from: place(low, from), to: place(high, to) });
        }
        out.extend(cuts.get(outline.after(i)).copied().flatten().map(|cut| Stretch::Corner(cut.corner)));
        first = i + 1;
    }
    Some(out)
}

/// Whether the segment goes anywhere: one that does not is no part of an outline, and makes no corner.
fn has_length(segment: &PathSeg) -> bool {
    let cubic = cubic_of(segment);
    [cubic.p1, cubic.p2, cubic.p3].iter().any(|at| at.distance(cubic.p0) >= NO_LENGTH)
}

/// The segment as a cubic. A line is one that is walked evenly.
fn cubic_of(segment: &PathSeg) -> CubicBez {
    match *segment {
        PathSeg::Line(line) => CubicBez::new(line.p0, line.p0.lerp(line.p1, 1.0 / 3.0), line.p0.lerp(line.p1, 2.0 / 3.0), line.p1),
        PathSeg::Quad(quad) => quad.raise(),
        PathSeg::Cubic(cubic) => cubic,
    }
}

/// The direction from the first point to the next one that stands off it.
fn direction([from, points @ ..]: [Point; 4]) -> Vec2 {
    points.into_iter().map(|at| at - from).find(|way| way.hypot() > NO_LENGTH).unwrap_or(Vec2::ZERO)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/geom/src/corners/outline/tests.rs"]
mod tests;

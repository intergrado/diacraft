//! One run of a drawn path of a master's figure: the points along it, a curve followed by steps, and the corners that a rounding finds in it. Every length is in inches on a page with no drawing
//! scale.

use diacraft_geom::{Bound, DrawStep, GeomRow, build_row_draws, is_closed};
use kurbo::{Affine, Point, Rect, Size};

use super::piece::Piece;
use super::work_left::WorkLeft;

/// Paths this close, in inches, meet: a built value is worked out to nine decimals, and a curve is followed much closer than this.
pub(super) const TOUCH: f64 = 1.0e-3;

/// A join is a corner when its two directions differ by more than this, in radians, and do not fold back on each other.
pub(super) const TURN: f64 = 1.0e-3;

/// The widest line of the Weight menu, in inches (6 pt): two bands of one shape that stand this close belong to one figure.
pub(super) const WIDEST_LINE: f64 = 6.0 / 72.0;

/// The widest radius that a theme or a scheme of DiaCraft's rounds corners by, in inches (`vt:lineEx`'s `rndg` of 152,400 EMU).
const WIDEST: f64 = 1.0 / 6.0;

/// A gap less deep than this, in inches, cannot be seen: the rounding of a corner whose sides are that short opens none.
const SEEN: f64 = 0.004;

/// The most pieces that one section may draw: past them the figure is not measured.
const MAX_PIECES: usize = 20_000;

/// A run of a drawn path.
#[derive(Clone, Debug)]
pub(super) struct Run {
    /// The points along it, a curve followed by steps.
    points: Vec<Point>,
    /// The box round the points.
    reach: Rect,
    /// Whether it comes back to its start.
    closed: bool,
    /// Whether two of its straight or arc segments meet at a turn.
    corner: bool,
    /// What the widest rounding cuts away at each corner that shows: where the cut begins on one side, the corner, and where it ends on the other side. Only a run of straight lines alone is
    /// rounded (`crates/render/src/painting/line/corners.rs`).
    cuts: Vec<[Point; 3]>,
    /// Whether it is an edge of a line that is drawn as an area: a filled path with no line of its own, in a shape that is filled with the color of its line.
    band: bool,
}

impl Run {
    /// The runs of the `rows` of one `Geometry` section, for a shape of `size` that `place` puts into the figure's frame; `None` once there is no work left for them.
    pub(super) fn of_rows(rows: &[GeomRow], size: Size, place: Affine, left: &mut WorkLeft) -> Option<Vec<Run>> {
        left.charge(rows.len())?;
        let bound = Bound { path_elements: MAX_PIECES, ..Bound::default() };
        let Ok(draws) = build_row_draws(rows, size, bound) else { return Some(Vec::new()) };
        let mut runs: Vec<Vec<Piece>> = vec![Vec::new()];
        let mut pen = Point::ORIGIN;
        for draw in &draws.rows {
            left.charge(draw.steps.len())?;
            let rounds = rows.get(draw.first).is_some_and(is_rounded);
            for step in &draw.steps {
                let (control, to) = match *step {
                    DrawStep::Jump(to) => {
                        runs.push(Vec::new());
                        pen = to;
                        continue;
                    }
                    DrawStep::Line(to) => (None, to),
                    DrawStep::Quad(c, to) => (Some((pen.lerp(c, 2.0 / 3.0), to.lerp(c, 2.0 / 3.0))), to),
                    DrawStep::Cubic(c1, c2, to) => (Some((c1, c2)), to),
                };
                if let Some(run) = runs.last_mut() {
                    run.push(Piece { from: pen, control, to, rounds });
                }
                pen = to;
            }
        }
        let mut out = Vec::with_capacity(runs.len());
        for pieces in runs {
            out.extend(Run::of_pieces(&pieces, place, left)?);
        }
        Some(out)
    }

    /// The run of `pieces`, put into the figure's frame by `place`: none for a run of no length. The outer `None`: there is no work left.
    fn of_pieces(pieces: &[Piece], place: Affine, left: &mut WorkLeft) -> Option<Option<Run>> {
        let (Some(start), Some(end)) = (pieces.first(), pieces.last()) else { return Some(None) };
        // As the outline is built, in the shape's own frame: the two ends of an open arrowhead are close in a small figure, and its tip is a corner all the same.
        let closed = is_closed(start.from, end.to);
        let placed: Vec<Piece> = pieces.iter().map(|piece| piece.placed(place)).collect();
        let sides: Vec<Piece> = placed.iter().copied().filter(Piece::moves).collect();
        let (Some(first), Some(last)) = (sides.first().copied(), sides.last().copied()) else {
            return Some(placed.iter().find(|piece| piece.is_dot()).map(Run::dot));
        };
        let mut joins = sides.iter().zip(sides.iter().skip(1)).map(|(a, b)| (*a, *b)).chain(closed.then_some((last, first)));
        let corner = joins.any(|(a, b)| a.rounds && b.rounds && a.turns_into(b));
        let mut points = vec![first.from];
        for piece in &sides {
            piece.follow(|at| points.push(at));
        }
        left.charge(points.len())?;
        left.hold(points.len())?;
        let cuts = if sides.iter().all(|piece| piece.control.is_none()) { cuts_of(&points, closed) } else { Vec::new() };
        let reach = points.iter().fold(Rect::from_points(first.from, first.from), |all, at| all.union_pt(*at));
        Some(Some(Run { points, reach, closed, corner, cuts, band: false }))
    }

    /// The run of a line so short that round ends make a dot of it: it has no side and no corner, but a corner of another path that it stands at shows a gap beside it.
    fn dot(piece: &Piece) -> Run {
        Run {
            points: vec![piece.from, piece.to],
            reach: Rect::from_points(piece.from, piece.to),
            closed: false,
            corner: false,
            cuts: Vec::new(),
            band: false,
        }
    }

    /// The run as an edge of a line that is drawn as an area.
    pub(super) fn into_band(self) -> Run {
        Run { band: true, ..self }
    }

    /// How near `other`, a path of the same shape, may stand to a corner of this one and still be left with a gap by its rounding. Two edges of a band are rounded by one radius, so the band swells at
    /// its corners, and so does the slit between two bands.
    pub(super) fn reach_in_a_shape(&self, other: &Run) -> f64 {
        if self.band && other.band { WIDEST_LINE } else { TOUCH }
    }

    /// Whether a rounding finds a corner in it, were its arcs rounded too.
    pub(super) fn has_corner(&self) -> bool {
        self.corner
    }

    /// Whether the widest rounding cuts a corner of it that shows.
    pub(super) fn has_cut(&self) -> bool {
        !self.cuts.is_empty()
    }

    /// Whether it is an open path with a corner inside it.
    pub(super) fn is_open_corner(&self) -> bool {
        self.corner && !self.closed
    }

    /// Whether `other` stands `within` this distance of where the widest rounding of a theme cuts a corner of this path away, so that a gap shows there.
    pub(super) fn is_cut_at(&self, other: &Run, within: f64, left: &mut WorkLeft) -> Option<bool> {
        for [before, corner, after] in &self.cuts {
            left.charge(1)?;
            let reach = Rect::from_points(*before, *after).union_pt(*corner);
            if !overlap(reach, other.reach, within) {
                continue;
            }
            left.charge(other.points.len())?;
            let meets = |side: (Point, Point)| gap((*before, *corner), side) <= within || gap((*corner, *after), side) <= within;
            if other.sides().any(|side| overlap(reach, Rect::from_points(side.0, side.1), within) && meets(side)) {
                return Some(true);
            }
        }
        Some(false)
    }

    /// Whether the two paths meet: an end or a side of one lies on the other.
    pub(super) fn touches(&self, other: &Run, left: &mut WorkLeft) -> Option<bool> {
        left.charge(1)?;
        if !overlap(self.reach, other.reach, TOUCH) {
            return Some(false);
        }
        for a in self.sides() {
            left.charge(1)?;
            if !overlap(Rect::from_points(a.0, a.1), other.reach, TOUCH) {
                continue;
            }
            left.charge(other.points.len())?;
            if other.sides().any(|b| gap(a, b) <= TOUCH) {
                return Some(true);
            }
        }
        Some(false)
    }

    /// Whether the two are one outline drawn twice: every side of each lies on the other. An outline that lacks a side is another one: its ends are no corners, so a rounding leaves them.
    pub(super) fn is_outline_of(&self, other: &Run, left: &mut WorkLeft) -> Option<bool> {
        left.charge(self.points.len().saturating_mul(other.points.len()).saturating_mul(2))?;
        Some(self.lies_on(other) && other.lies_on(self))
    }

    /// Whether the ends and the middle of every side of this path are on `other`.
    fn lies_on(&self, other: &Run) -> bool {
        self.sides().flat_map(|(a, b)| [a, a.midpoint(b), b]).all(|at| other.sides().any(|side| distance(at, side) <= TOUCH))
    }

    /// The segments between its points.
    fn sides(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        self.points.iter().zip(self.points.iter().skip(1)).map(|(a, b)| (*a, *b))
    }
}

/// Whether a rounding rounds a corner that the segment of this row makes (a line or an arc).
fn is_rounded(row: &GeomRow) -> bool {
    matches!(
        row,
        GeomRow::LineTo { .. }
            | GeomRow::RelLineTo { .. }
            | GeomRow::PolylineTo { .. }
            | GeomRow::ArcTo { .. }
            | GeomRow::EllipticalArcTo { .. }
            | GeomRow::RelEllipticalArcTo { .. }
    )
}

/// What the widest rounding cuts away of the straight path through `points`, by the renderer's rule: as far along each side as the radius needs, and half of the side at most.
fn cuts_of(points: &[Point], closed: bool) -> Vec<[Point; 3]> {
    let corners = if closed { points.get(1..).unwrap_or_default() } else { points };
    let n = corners.len();
    if n < 3 {
        return Vec::new();
    }
    let at = |i: usize| corners.get(i % n).copied();
    let all = if closed { 0..n } else { 1..n.saturating_sub(1) };
    all.filter_map(|i| cut_at(at(i.saturating_add(n).saturating_sub(1))?, at(i)?, at(i.saturating_add(1))?)).collect()
}

/// What the widest rounding cuts away at `corner`, between the corner before it and the one after; `None` for a join that is no corner, and for a cut too small to see.
fn cut_at(before: Point, corner: Point, after: Point) -> Option<[Point; 3]> {
    let (back, on) = (before - corner, after - corner);
    let (long_back, long_on) = (back.hypot(), on.hypot());
    let angle = back.cross(on).atan2(back.dot(on)).abs();
    if angle < TURN || std::f64::consts::PI - angle < TURN {
        return None;
    }
    let (sine, tangent) = ((angle / 2.0).sin(), (angle / 2.0).tan());
    let along = (WIDEST / tangent).min(long_back / 2.0).min(long_on / 2.0);
    // How far the arc stands off the corner.
    let depth = along * tangent * (1.0 / sine - 1.0);
    (depth >= SEEN).then(|| [corner + back * (along / long_back), corner, corner + on * (along / long_on)])
}

/// Whether two boxes are `within` this distance of each other.
fn overlap(a: Rect, b: Rect, within: f64) -> bool {
    a.x0 <= b.x1 + within && b.x0 <= a.x1 + within && a.y0 <= b.y1 + within && b.y0 <= a.y1 + within
}

/// The distance between two segments.
fn gap(a: (Point, Point), b: (Point, Point)) -> f64 {
    let side = |line: (Point, Point), at: Point| (line.1 - line.0).cross(at - line.0);
    if side(a, b.0) * side(a, b.1) < 0.0 && side(b, a.0) * side(b, a.1) < 0.0 {
        return 0.0;
    }
    distance(a.0, b).min(distance(a.1, b)).min(distance(b.0, a)).min(distance(b.1, a))
}

/// The distance from `at` to the segment `side`.
fn distance(at: Point, side: (Point, Point)) -> f64 {
    let along = side.1 - side.0;
    let length = along.dot(along);
    let share = if length > 0.0 { ((at - side.0).dot(along) / length).clamp(0.0, 1.0) } else { 0.0 };
    at.distance(side.0 + along * share)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/theme/masters/run/tests.rs"]
mod tests;

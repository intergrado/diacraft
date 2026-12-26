//! One subpath of an outline as the closed line of points that its fill has.

use diacraft_geom::kurbo::{Point, Size};
use diacraft_geom::{Bound, DrawStep, GeomRow, build_row_draws};

use crate::read::elements::custom::{RowOut, Space};

/// The pieces a curve is cut into.
const PIECES: u32 = 8;

/// How near a point is to the line of a figure that it is on it, as a share of the figure's box: a curve cut into [`PIECES`] pieces is nearer to itself than this.
const NEAR: f64 = 0.01;

/// What the curves of one subpath may cost: no row of a path is a spline, and an arc is a few curves.
const BOUND: Bound = Bound { curve_work: 0, path_elements: 16_384 };

/// One subpath of an outline as the closed line of points that its fill has.
pub(super) struct Ring {
    points: Vec<Point>,
    /// The corners of its box.
    low: Point,
    high: Point,
}

/// Where a point is to a ring.
enum Meets {
    Line,
    Inside,
    Outside,
}

impl Ring {
    /// The ring of a subpath's `rows` in the frame of `space`; none for rows that draw no line of numbers.
    pub(super) fn of(rows: &[RowOut], space: Space) -> Option<Ring> {
        let rows: Vec<GeomRow> = rows.iter().map(drawn).collect::<Option<_>>()?;
        let draws = build_row_draws(&rows, Size::new(space.w, space.h), BOUND).ok()?;
        let mut points: Vec<Point> = Vec::new();
        for step in draws.rows.iter().flat_map(|row| &row.steps) {
            let pen = points.last().copied().unwrap_or_default();
            match *step {
                DrawStep::Jump(to) | DrawStep::Line(to) => points.push(to),
                DrawStep::Quad(c, to) => points.extend(cut(|t| pen.lerp(c, t).lerp(c.lerp(to, t), t))),
                DrawStep::Cubic(a, b, to) => points.extend(cut(|t| {
                    let (first, middle, last) = (pen.lerp(a, t), a.lerp(b, t), b.lerp(to, t));
                    first.lerp(middle, t).lerp(middle.lerp(last, t), t)
                })),
            }
        }
        let first = *points.first().filter(|_| points.iter().all(|p| p.is_finite()))?;
        let low = points.iter().fold(first, |low, p| Point::new(low.x.min(p.x), low.y.min(p.y)));
        let high = points.iter().fold(first, |high, p| Point::new(high.x.max(p.x), high.y.max(p.y)));
        Some(Ring { points, low, high })
    }

    /// Whether every point of the ring, and the middle of each of its edges, is in what the rings `figure` fill together by odd crossings, or on the line of one. The edges looked at are counted
    /// in `steps`.
    pub(super) fn is_on(&self, figure: &[Ring], steps: &mut u64) -> bool {
        let Some((low, high)) = figure
            .iter()
            .map(|ring| (ring.low, ring.high))
            .reduce(|(low, high), (l, h)| (Point::new(low.x.min(l.x), low.y.min(l.y)), Point::new(high.x.max(h.x), high.y.max(h.y))))
        else {
            return false;
        };
        let near = NEAR * (high - low).hypot();
        if near <= 0.0 || self.low.x < low.x - near || self.low.y < low.y - near || self.high.x > high.x + near || self.high.y > high.y + near {
            return false;
        }
        let mut is_held = |p: Point| {
            let mut inside = false;
            for ring in figure {
                *steps = steps.saturating_add(u64::try_from(ring.points.len()).unwrap_or(u64::MAX));
                match ring.meets(p, near) {
                    Meets::Line => return true,
                    Meets::Inside => inside = !inside,
                    Meets::Outside => {}
                }
            }
            inside
        };
        edges(&self.points).all(|(a, b)| is_held(a) && is_held(a.midpoint(b)))
    }

    /// Where `p` is to the ring: no further than `near` from its line, or inside it by odd crossings, or outside.
    fn meets(&self, p: Point, near: f64) -> Meets {
        let mut inside = false;
        for (a, b) in edges(&self.points) {
            let along = b - a;
            let length = along.hypot2();
            let share = if length > 0.0 { ((p - a).dot(along) / length).clamp(0.0, 1.0) } else { 0.0 };
            if (p - a.lerp(b, share)).hypot() <= near {
                return Meets::Line;
            }
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * along.x {
                inside = !inside;
            }
        }
        if inside { Meets::Inside } else { Meets::Outside }
    }
}

/// The points of a curve after its first, by the share of the way along it.
fn cut(at: impl Fn(f64) -> Point) -> impl Iterator<Item = Point> {
    (1..=PIECES).map(move |piece| at(f64::from(piece) / f64::from(PIECES)))
}

/// The edges of the closed line through `points`.
fn edges(points: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    points.iter().copied().zip(points.iter().copied().cycle().skip(1))
}

/// The row that the path of an outline made, as the canvas draws it.
fn drawn((kind, cells): &RowOut) -> Option<GeomRow> {
    let at = |name: &str| cells.iter().find(|(cell, _)| *cell == name).and_then(|(_, cell)| cell.value.as_ref()?.number());
    let (x, y) = (at("X")?, at("Y")?);
    Some(match *kind {
        "MoveTo" => GeomRow::MoveTo { x, y },
        "LineTo" => GeomRow::LineTo { x, y },
        "RelMoveTo" => GeomRow::RelMoveTo { x, y },
        "RelLineTo" => GeomRow::RelLineTo { x, y },
        "RelCubBezTo" => GeomRow::RelCubBezTo { x, y, c1_x: at("A")?, c1_y: at("B")?, c2_x: at("C")?, c2_y: at("D")? },
        "RelQuadBezTo" => GeomRow::RelQuadBezTo { x, y, c_x: at("A")?, c_y: at("B")? },
        "EllipticalArcTo" => GeomRow::EllipticalArcTo { x, y, mid_x: at("A")?, mid_y: at("B")?, angle: at("C")?, ratio: at("D")? },
        "Ellipse" => GeomRow::Ellipse { x, y, first_x: at("A")?, first_y: at("B")?, second_x: at("C")?, second_y: at("D")? },
        _ => return None,
    })
}

//! A point of a connector's route as an outline along the route reads it: the texts that name its place in a formula, and the place.

use std::sync::Arc;

use diacraft_doc::{Row, Value, round9};
use diacraft_geom::cubic::SAME;
use diacraft_geom::kurbo::{CubicBez, ParamCurve, ParamCurveArclen, Point, QuadBez, Size};
use diacraft_geom::{Bound, DrawStep, GeomRow, Nurbs, build_row_draws};

/// How long a piece of a curve is that is drawn as a line, in inches, where the whole curve takes no more than [`WHOLE_CURVE`] of them.
const PIECE: f64 = 0.08;

/// About how many lines a curve is drawn as at the most.
const WHOLE_CURVE: f64 = 192.0;

/// The fewest and the most lines one cubic of a curve is drawn as.
const LEAST_PIECES: f64 = 2.0;
const MOST_PIECES: f64 = 64.0;

/// The share of a piece that the first and the last line of a curve are, so that the flat end of an arrow stands square to the curve and not to a chord of it.
const END_PIECE: f64 = 0.125;

/// The most points of a route that an outline is made along: a route of more has none.
pub(super) const MOST_POINTS: usize = 512;

/// A point of a connector's route as an outline along the route reads it: the texts that name its place in a formula, and the place.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct RoutePoint {
    pub(super) x: String,
    pub(super) y: String,
    /// In the connector's own frame, inches.
    pub(super) at: (f64, f64),
}

impl RoutePoint {
    /// The end of the row of the number `ix` of the route's section.
    fn of_row(ix: u32, at: (f64, f64)) -> RoutePoint {
        RoutePoint { x: format!("Geometry1.X{ix}"), y: format!("Geometry1.Y{ix}"), at }
    }

    /// A point of a curve, which no cell holds: the place is the one that the formulas name, to nine places.
    fn of_curve(at: (f64, f64)) -> RoutePoint {
        let at = (round9(at.0), round9(at.1));
        RoutePoint { x: number(at.0), y: number(at.1), at }
    }

    fn distance(&self, to: (f64, f64)) -> f64 {
        (self.at.0 - to.0).hypot(self.at.1 - to.1)
    }
}

/// The points of the route that `rows` draw, two or more, one for each place, and whether the route is a curve, whose points are places along it. `None` for a route that is not read: one
/// row, a row with no place, or more than [`MOST_POINTS`] points.
pub(super) fn points_of(rows: &[Arc<Row>]) -> Option<(Vec<RoutePoint>, bool)> {
    let mut points: Vec<RoutePoint> = Vec::new();
    let mut curved = false;
    for row in rows.iter().filter(|row| !row.del) {
        let end = (number_of(row, "X")?, number_of(row, "Y")?);
        if row.row_type.as_deref() == Some("NURBSTo")
            && let Some(pen) = points.last().map(|p| p.at)
        {
            curved = true;
            points.extend(along(pen, row, end).into_iter().map(RoutePoint::of_curve));
        }
        let point = RoutePoint::of_row(row.ix?, end);
        let is_begin = points.len() < 2;
        match points.last_mut() {
            // The begin stays the row it is. Any other place that comes again is named by the later row: the last one follows the width of the frame.
            Some(last) if last.distance(end) < SAME => {
                if !is_begin {
                    *last = point;
                }
            }
            _ => points.push(point),
        }
        if points.len() > MOST_POINTS {
            return None;
        }
    }
    // A route of no length has its two ends, so that it has an outline when its ends move apart.
    if points.len() == 1
        && let Some(last) = rows.iter().rfind(|row| !row.del).filter(|_| rows.len() > 1)
    {
        points.push(RoutePoint::of_row(last.ix?, (number_of(last, "X")?, number_of(last, "Y")?)));
    }
    (points.len() > 1).then_some((points, curved))
}

/// The points of a curve with the part under the head at its begin (else its end) taken off, `reach` from there: the head rides on the line from the curve to its tip, and its base is on the curve
/// (S-R44). A curve that is shorter than its head stays whole.
pub(super) fn trimmed(points: Vec<RoutePoint>, reach: f64, begin: bool) -> Vec<RoutePoint> {
    let mut from_tip = points;
    if !begin {
        from_tip.reverse();
    }
    let cut = from_tip.first().map(|tip| tip.at).and_then(|tip| {
        let past = from_tip.iter().position(|point| point.distance(tip) >= reach).filter(|past| past.saturating_add(1) < from_tip.len())?;
        let (outer, inner) = (from_tip.get(past)?.at, from_tip.get(past.checked_sub(1)?)?.at);
        Some((past, at_distance(tip, (outer, inner), reach)))
    });
    if let Some((past, at)) = cut {
        from_tip.splice(1..past, [RoutePoint::of_curve(at)]);
        // The cut may fall on the point past it.
        if from_tip.len() > 3 && from_tip.get(2).is_some_and(|next| next.distance(at) < SAME) {
            from_tip.remove(2);
        }
    }
    if !begin {
        from_tip.reverse();
    }
    from_tip
}

/// The place on the line from `outer`, at `reach` or more from `tip`, to `inner`, nearer than it, that is `reach` from it.
fn at_distance(tip: (f64, f64), (outer, inner): ((f64, f64), (f64, f64)), reach: f64) -> (f64, f64) {
    let (dx, dy) = (inner.0 - outer.0, inner.1 - outer.1);
    let (fx, fy) = (outer.0 - tip.0, outer.1 - tip.1);
    let (a, b, c) = (dx * dx + dy * dy, 2.0 * (fx * dx + fy * dy), fx * fx + fy * fy - reach * reach);
    let share = (-b - (b * b - 4.0 * a * c).max(0.0).sqrt()) / (2.0 * a);
    let share = if share.is_finite() { share.clamp(0.0, 1.0) } else { 0.0 };
    (outer.0 + dx * share, outer.1 + dy * share)
}

/// The places between the ends of the curve that `row` draws from `pen` to `end`; none for a curve that cannot be read, which is then the line between them.
fn along(pen: (f64, f64), row: &Row, end: (f64, f64)) -> Vec<(f64, f64)> {
    let nurbs = row.cells.get("E").and_then(|cell| cell.value.as_ref()).and_then(|value| Nurbs::from_text(value.text()).ok());
    let number = |name: &str, unset: f64| number_of(row, name).unwrap_or(unset);
    let curve = GeomRow::NurbsTo {
        x: end.0,
        y: end.1,
        second_last_knot: number("A", 0.0),
        last_weight: number("B", 1.0),
        first_knot: number("C", 0.0),
        first_weight: number("D", 1.0),
        nurbs,
    };
    let Ok(drawn) = build_row_draws(&[GeomRow::MoveTo { x: pen.0, y: pen.1 }, curve], Size::ZERO, Bound::default()) else { return Vec::new() };
    let mut cubics: Vec<CubicBez> = Vec::new();
    let mut from = Point::new(pen.0, pen.1);
    for step in drawn.rows.iter().flat_map(|row| row.steps.iter()) {
        let (cubic, to) = match *step {
            DrawStep::Cubic(a, b, to) => (Some(CubicBez::new(from, a, b, to)), to),
            DrawStep::Quad(a, to) => (Some(QuadBez::new(from, a, to).raise()), to),
            DrawStep::Line(to) => (Some(CubicBez::new(from, from.lerp(to, 1.0 / 3.0), from.lerp(to, 2.0 / 3.0), to)), to),
            DrawStep::Jump(to) => (None, to),
        };
        cubics.extend(cubic);
        from = to;
        if cubics.len() > MOST_POINTS {
            break;
        }
    }
    let lengths: Vec<f64> = cubics.iter().map(|cubic| cubic.arclen(PIECE * 0.1)).collect();
    let piece = PIECE.max(lengths.iter().sum::<f64>() / WHOLE_CURVE);
    let last = cubics.len().saturating_sub(1);
    let mut out = Vec::new();
    for (at, (cubic, length)) in cubics.iter().zip(lengths).enumerate() {
        let pieces = (length / piece).ceil().clamp(LEAST_PIECES, MOST_PIECES);
        let mut place = |k: f64| {
            let p = cubic.eval(k / pieces);
            out.push((p.x, p.y));
        };
        if at == 0 {
            place(END_PIECE);
        }
        let mut k = 1.0;
        while k < pieces {
            place(k);
            k += 1.0;
        }
        if at == last {
            place(pieces - END_PIECE);
        }
        place(pieces);
        if out.len() > MOST_POINTS {
            break;
        }
    }
    out
}

/// The number a cell of a row holds.
fn number_of(row: &Row, name: &str) -> Option<f64> {
    row.cells.get(name)?.value.as_ref()?.number().filter(|n| n.is_finite())
}

/// A number as a term of a formula.
fn number(n: f64) -> String {
    let text = Value::number9(n).text().to_owned();
    if text.starts_with('-') { format!("({text})") } else { text }
}

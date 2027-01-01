//! The markers of the line ends whose outlines have arcs of circles: 5, 6 and 8 are solid heads, 17, 18 and 19 their rings, and 7 is a head open at the back
//! with a spine. The outline is `diacraft-geom`'s, turned into the marker's frame: x across, y back from the vertex, in units of
//! `S`. A side moved inward by the band keeps an arc's centre and changes its radius, so the inner edge of a band is arcs as well, and the path is written with
//! one cubic curve for each arc.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use diacraft_geom::{LineEndCurve, line_end_outline};
use kurbo::{Point, Vec2};

use super::{IPt, Piece, thousandths};

/// Where the middle of an inset's back must be behind the moved tip for the ring to have a hole, in `S`: two of the thousandths that the marker is written in.
const LEAST_HOLE: f64 = 0.002;

/// The straight lines that stand for each arc where a marker's box and its covering are worked out.
const FLAT_STEPS: u32 = 32;

/// The sides of a head in the marker's frame: from the vertex to the corner at x = 1, the back to the corner at x = −1, and home.
struct Head {
    right: LineEndCurve,
    back: LineEndCurve,
    left: LineEndCurve,
}

/// A contour: sides that run on from one another back to where it began, the outer one running positive and a hole negative.
pub(super) type Contour = Vec<LineEndCurve>;

impl Head {
    fn whole(&self) -> Contour {
        vec![self.right, self.back, self.left]
    }
}

/// The piece of line end `number` at band β (0 for a solid one); `None` for a number with no arcs.
pub(super) fn piece(number: u32, beta: f64) -> Option<Piece> {
    let head = head_of(number)?;
    let contours = match number {
        7 => vec![open_with_spine(&head, beta)],
        17..=19 => ring(&head, beta),
        _ => vec![head.whole()],
    };
    Some(Piece::Curved(contours))
}

/// The outline of `number` as a head; the open head of 7 gets the straight back that the `head(slim, straight)` has.
fn head_of(number: u32) -> Option<Head> {
    let curves: Vec<LineEndCurve> = line_end_outline(i64::from(number))?.curves().iter().map(turned).collect();
    match *curves.as_slice() {
        [right, back, left] => Some(Head { right, back, left }),
        // The open outline of 7 runs from the corner (1, 2) through the tip to (−1, 2): each side is turned round to run as a head's does.
        [first, second] => {
            let (right, left) = (reversed(&first), reversed(&second));
            Some(Head { right, back: LineEndCurve::Line { from: right.point(1.0), to: left.point(0.0) }, left })
        }
        _ => None,
    }
}

/// A side from the mark's frame (x back, y across) in the marker's (x across, y back): the two axes change places, which turns an arc the other way.
fn turned(curve: &LineEndCurve) -> LineEndCurve {
    let swap = |p: Point| Point::new(p.y, p.x);
    match *curve {
        LineEndCurve::Line { from, to } => LineEndCurve::Line { from: swap(from), to: swap(to) },
        LineEndCurve::Arc { centre, radius, start, sweep } => {
            LineEndCurve::Arc { centre: swap(centre), radius, start: FRAC_PI_2 - start, sweep: -sweep }
        }
    }
}

fn reversed(curve: &LineEndCurve) -> LineEndCurve {
    match *curve {
        LineEndCurve::Line { from, to } => LineEndCurve::Line { from: to, to: from },
        LineEndCurve::Arc { centre, radius, start, sweep } => LineEndCurve::Arc { centre, radius, start: start + sweep, sweep: -sweep },
    }
}

/// The part of the line or the circle of `side` from `from` to `to`, the shorter way round.
fn part(side: &LineEndCurve, from: Point, to: Point) -> LineEndCurve {
    match *side {
        LineEndCurve::Line { .. } => LineEndCurve::Line { from, to },
        LineEndCurve::Arc { centre, radius, .. } => {
            let angle = |p: Point| (p - centre).atan2();
            let mut sweep = (angle(to) - angle(from)).rem_euclid(TAU);
            if sweep > PI {
                sweep -= TAU;
            }
            LineEndCurve::Arc { centre, radius, start: angle(from), sweep }
        }
    }
}

/// Where the lines and the circles of `side` and `other` meet: none, one point or two.
fn meets(side: &LineEndCurve, other: &LineEndCurve) -> Vec<Point> {
    match (*side, *other) {
        (LineEndCurve::Line { from, to }, LineEndCurve::Arc { centre, radius, .. })
        | (LineEndCurve::Arc { centre, radius, .. }, LineEndCurve::Line { from, to }) => line_circle(from, to, centre, radius),
        (LineEndCurve::Arc { centre: a, radius: r, .. }, LineEndCurve::Arc { centre: b, radius: q, .. }) => circle_circle((a, r), (b, q)),
        (LineEndCurve::Line { from: a, to: b }, LineEndCurve::Line { from: c, to: d }) => {
            let (u, v) = (b - a, d - c);
            let across = u.cross(v);
            if across.abs() > 1.0e-12 { vec![a + u * ((c - a).cross(v) / across)] } else { Vec::new() }
        }
    }
}

fn line_circle(from: Point, to: Point, centre: Point, radius: f64) -> Vec<Point> {
    let way = (to - from).normalize();
    let off = from - centre;
    let half = off.dot(way);
    let under = half * half - (off.hypot2() - radius * radius);
    if under.is_nan() || under < 0.0 {
        return Vec::new();
    }
    vec![from + way * (-half - under.sqrt()), from + way * (-half + under.sqrt())]
}

fn circle_circle((a, r): (Point, f64), (b, q): (Point, f64)) -> Vec<Point> {
    let apart = b - a;
    let d = apart.hypot();
    let along = (r * r - q * q + d * d) / (2.0 * d);
    let under = r * r - along * along;
    if under.is_nan() || under < 0.0 {
        return Vec::new();
    }
    let middle = a + apart * (along / d);
    let across = Vec2::new(-apart.y, apart.x) * (under.sqrt() / d);
    vec![middle + across, middle - across]
}

/// The meeting of `side` and `other` that is at x > 0 and y > 0, the nearest to the corner (1, 2): the one that lies in the head.
fn corner(side: &LineEndCurve, other: &LineEndCurve) -> Option<Point> {
    let home = Point::new(1.0, 2.0);
    meets(side, other).into_iter().filter(|p| p.x > 0.0 && p.y > 0.0).min_by(|a, b| a.distance(home).total_cmp(&b.distance(home)))
}

fn mirror(p: Point) -> Point {
    Point::new(-p.x, p.y)
}

/// The head less its inset by β: the outline and, running the other way, the edge of the hole; the head alone where the moved tip has reached the middle of the
/// moved back.
fn ring(head: &Head, beta: f64) -> Vec<Contour> {
    let whole = vec![head.whole()];
    let (right, back, left) = (head.right.parallel(beta), head.back.parallel(beta), head.left.parallel(beta));
    let axis = LineEndCurve::Line { from: Point::new(0.0, 0.0), to: Point::new(0.0, 1.0) };
    let tip = meets(&right, &axis).into_iter().filter(|p| p.y > 0.0).min_by(|a, b| a.y.total_cmp(&b.y));
    let (Some(tip), Some(end)) = (tip, corner(&right, &back)) else { return whole };
    let left_open = tip.y + LEAST_HOLE <= back.point(0.5).y;
    if !left_open {
        return whole;
    }
    let hole = vec![part(&left, tip, mirror(end)), part(&back, mirror(end), end), part(&right, end, tip)];
    vec![head.whole(), hole]
}

/// The head of 7: the band along every side but the back, joined with the spine from the vertex to the back. What stays bare is a notch on each side of the spine,
/// between it and the moved side; where the moved side meets the back within half a band of the axis, there is none and the whole head is filled.
fn open_with_spine(head: &Head, beta: f64) -> Contour {
    let right = head.right.parallel(beta);
    let back = head.back;
    let edge = LineEndCurve::Line { from: Point::new(beta / 2.0, 0.0), to: Point::new(beta / 2.0, 2.0) };
    let found = corner(&right, &back).zip(meets(&right, &edge).into_iter().filter(|p| p.y > 0.0 && p.y < 2.0).min_by(|a, b| a.y.total_cmp(&b.y)));
    let Some((end, spine)) = found.filter(|(end, _)| end.x > beta / 2.0) else { return head.whole() };
    let line = |from: Point, to: Point| LineEndCurve::Line { from, to };
    let (foot, far) = (Point::new(beta / 2.0, 2.0), head.back.point(0.0));
    vec![
        head.right,
        line(far, end),
        part(&right, end, spine),
        line(spine, foot),
        line(foot, mirror(foot)),
        line(mirror(foot), mirror(spine)),
        part(&head.left.parallel(beta), mirror(spine), mirror(end)),
        line(mirror(end), mirror(far)),
        head.left,
    ]
}

/// The corners of each contour, its arcs as [`FLAT_STEPS`] straight lines, in thousandths of `S`: for the box of the marker and for what it covers.
pub(super) fn flat(contours: &[Contour]) -> Vec<Vec<IPt>> {
    contours
        .iter()
        .map(|contour| {
            let mut out: Vec<IPt> = Vec::new();
            for curve in contour {
                let steps = if matches!(curve, LineEndCurve::Line { .. }) { 1 } else { FLAT_STEPS };
                for step in 0..=steps {
                    let p = curve.point(f64::from(step) / f64::from(steps));
                    let q = (thousandths(p.x), thousandths(p.y));
                    if out.last() != Some(&q) {
                        out.push(q);
                    }
                }
            }
            while out.len() > 1 && out.first() == out.last() {
                out.pop();
            }
            out
        })
        .collect()
}

/// A contour as `M x y`, then `L x y` for a straight side and `C …` for an arc, then `Z`, moved by (−`dx`, −`dy`). A straight side that ends where the contour
/// began is left to `Z`.
pub(super) fn path(contour: &[LineEndCurve], dx: i64, dy: i64) -> String {
    let at = |p: Point| format!("{} {}", thousandths(p.x) - dx, thousandths(p.y) - dy);
    let Some(first) = contour.first() else { return String::new() };
    let start = first.point(0.0);
    let mut out = format!("M {}", at(start));
    for (index, curve) in contour.iter().enumerate() {
        match *curve {
            LineEndCurve::Line { to, .. } => {
                if index + 1 < contour.len() || at(to) != at(start) {
                    out.push_str(&format!(" L {}", at(to)));
                }
            }
            LineEndCurve::Arc { radius, start: from, sweep, .. } => {
                // The handles of the cubic that stands for an arc of the angle θ are 4/3 × tan(θ/4) of the radius long.
                let handle = 4.0 / 3.0 * (sweep / 4.0).tan() * radius;
                let turn = |angle: f64| Vec2::new(-angle.sin(), angle.cos()) * handle;
                let (p0, p1) = (curve.point(0.0), curve.point(1.0));
                out.push_str(&format!(" C {} {} {}", at(p0 + turn(from)), at(p1 - turn(from + sweep)), at(p1)));
            }
        }
    }
    out.push_str(" Z");
    out
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/styles/marker_art/arcs/tests.rs"]
mod tests;

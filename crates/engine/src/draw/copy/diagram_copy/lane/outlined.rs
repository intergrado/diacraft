//! A closed run of straight sides along the axes, with quarter arcs at corners that are round: the outline of a box, square or round-cornered.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use diacraft_geom::kurbo::{Point, Rect, Vec2};

use super::super::outline::Step;
use super::NEAR;

/// How far a sweep is from a quarter of a turn, in radians.
const QUARTER: f64 = 1.0e-3;

/// The box of a run and the radius of each of its corners, `[bottom left, bottom right, top right, top left]` in the shape's own frame (y up), 0 for a square one.
pub(in super::super) struct Outlined {
    pub rect: Rect,
    pub corners: [f64; 4],
}

/// A side of the run: straight, or an arc with its radius and signed sweep.
struct Edge {
    from: Point,
    to: Point,
    arc: Option<(f64, f64)>,
}

/// The box that `steps` outlines; `None` for any other run.
pub(in super::super) fn outlined(steps: &[Step]) -> Option<Outlined> {
    let edges = edges(steps)?;
    let mut ends = edges.iter().flat_map(|edge| [edge.from, edge.to]);
    let first = ends.next()?;
    let rect = ends.fold(Rect::from_points(first, first), |rect, p| rect.union_pt(p));
    if !(rect.width() > NEAR && rect.height() > NEAR) {
        return None;
    }
    let points = [Point::new(rect.x0, rect.y0), Point::new(rect.x1, rect.y0), Point::new(rect.x1, rect.y1), Point::new(rect.x0, rect.y1)];
    // Which way the box lies from each corner.
    let inward = [Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0), Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0)];
    let mut corners = [0.0; 4];
    let mut square = [false; 4];
    let mut round = [false; 4];
    for edge in &edges {
        match edge.arc {
            None => {
                if !on_a_side(edge, rect) {
                    return None;
                }
                for (held, point) in square.iter_mut().zip(points) {
                    *held |= edge.from.distance(point) <= NEAR || edge.to.distance(point) <= NEAR;
                }
            }
            Some((radius, sweep)) => {
                let at = (0..4).find(|&i| turns_at(edge, points[i], inward[i], radius, sweep))?;
                if round[at] {
                    return None;
                }
                (round[at], corners[at]) = (true, radius);
            }
        }
    }
    // Each corner is passed once, square or round, and the run holds the area of such a box, so it goes round it once.
    let cut: f64 = corners.iter().map(|r| r * r * (1.0 - FRAC_PI_4)).sum();
    let held = square.iter().zip(round).all(|(square, round)| *square != round);
    let tolerance = NEAR * (rect.width() + rect.height());
    (held && (area(&edges).abs() - (rect.width() * rect.height() - cut)).abs() <= tolerance).then_some(Outlined { rect, corners })
}

/// The sides of a closed run of lines and quarter arcs of circles, those of no length left out.
fn edges(steps: &[Step]) -> Option<Vec<Edge>> {
    let [Step::Move(start), middle @ .., Step::Close] = steps else { return None };
    let mut edges = Vec::with_capacity(middle.len() + 1);
    let mut at = *start;
    for step in middle {
        let (to, arc) = match *step {
            Step::Line(to) => (to, None),
            Step::Arc { to, radii, sweep, .. } => {
                if at.distance(to) > NEAR && !((radii.x - radii.y).abs() <= NEAR && (sweep.abs() - FRAC_PI_2).abs() <= QUARTER) {
                    return None;
                }
                (to, Some(((radii.x + radii.y) / 2.0, sweep)))
            }
            _ => return None,
        };
        if at.distance(to) > NEAR {
            edges.push(Edge { from: at, to, arc });
        }
        at = to;
    }
    if at.distance(*start) > NEAR {
        edges.push(Edge { from: at, to: *start, arc: None });
    }
    Some(edges)
}

/// Whether a straight side lies along a side of `rect`.
fn on_a_side(edge: &Edge, rect: Rect) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= NEAR;
    let upright = near(edge.from.x, edge.to.x) && (near(edge.from.x, rect.x0) || near(edge.from.x, rect.x1));
    let level = near(edge.from.y, edge.to.y) && (near(edge.from.y, rect.y0) || near(edge.from.y, rect.y1));
    upright || level
}

/// Whether the arc of `edge` rounds the corner at `point`, whose box lies towards `inward`: it joins the two sides there, about a centre inside the box, and bulges to the corner.
fn turns_at(edge: &Edge, point: Point, inward: Vec2, radius: f64, sweep: f64) -> bool {
    let level = point + Vec2::new(inward.x * radius, 0.0);
    let upright = point + Vec2::new(0.0, inward.y * radius);
    let joins = |a: Point, b: Point| edge.from.distance(a) <= NEAR && edge.to.distance(b) <= NEAR;
    if !(joins(level, upright) || joins(upright, level)) {
        return false;
    }
    let centre = point + Vec2::new(inward.x * radius, inward.y * radius);
    let turned = ((edge.to - centre).atan2() - (edge.from - centre).atan2() + PI).rem_euclid(TAU) - PI;
    (turned - sweep).abs() <= QUARTER
}

/// The signed area that the sides hold: that of the polygon of their ends, and of each arc's part past its chord.
fn area(edges: &[Edge]) -> f64 {
    let polygon: f64 = edges.iter().map(|edge| edge.from.x * edge.to.y - edge.to.x * edge.from.y).sum::<f64>() / 2.0;
    let arcs: f64 = edges.iter().filter_map(|edge| edge.arc).map(|(r, sweep)| r * r / 2.0 * (sweep - sweep.sin())).sum();
    polygon + arcs
}

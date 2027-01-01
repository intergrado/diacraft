//! A row of dots: each a square as wide as the pen, all of them as strong as the first and the same way apart.

use egui::{Mesh, Pos2, Rect, Shape, Stroke, Vec2, pos2};

use super::pattern::LEAST_MARKS;
use super::stretch::{Stretch, length};

/// The longest mark of a pattern that is a dot, in line weights.
const LONGEST_DOT: u8 = 1;
/// How far a stretch may stand off a level or an upright line and still lie along the pixels, in points.
const LEVEL: f32 = 0.05;
/// How far the length of a mark may be off the pen's width for a dot, as a share of it.
const SAME: f32 = 0.02;
/// How far below the middle between two pixels a place still goes to the upper one, in pixels: the last digits of a sum do not say to which of the two a dot goes.
const TIE: f32 = 1.0 / 256.0;

/// Whether a mark of a pattern, given in line weights, is a dot: it is a pen long, whatever the size of the line.
pub(super) fn is_dot(mark: u8) -> bool {
    mark <= LONGEST_DOT
}

/// Whether all marks of `table` are dots.
pub(crate) fn is_dotted(table: &[u8]) -> bool {
    table.iter().step_by(2).all(|mark| is_dot(*mark))
}

/// The `mark` of a line that has dashes too, as a whole square of the screen's pixels where it is a dot of a level or an upright stretch, and as it is where it is none. The painter rounds both ends of a
/// short level segment to the middle of a pixel: a dot that is no longer than a pixel and a half is then of no length at all, and is not seen.
pub(super) fn seen(mark: Shape, scaling: f32) -> Shape {
    let Shape::LineSegment { points: [a, b], stroke } = mark else { return mark };
    let is_along = (a.x - b.x).abs() <= LEVEL || (a.y - b.y).abs() <= LEVEL;
    if !(is_along && has_pixels(scaling) && (a.distance(b) - stroke.width).abs() <= stroke.width * SAME) {
        return mark;
    }
    let side = side(stroke, scaling);
    let corner = |along: f32| on_a_pixel(along * scaling - side / 2.0) / scaling;
    let middle = a + (b - a) / 2.0;
    let mut square = Mesh::default();
    square.add_colored_rect(Rect::from_min_size(pos2(corner(middle.x), corner(middle.y)), Vec2::splat(side / scaling)), stroke.color);
    Shape::mesh(square)
}

/// Whether `scaling` pixels make a point of a screen.
fn has_pixels(scaling: f32) -> bool {
    scaling.is_finite() && scaling > 0.0
}

/// The edge between two pixels that `place` is nearest to, in pixels.
fn on_a_pixel(place: f32) -> f32 {
    (place + TIE).round()
}

/// The side of a dot that is a whole square of pixels, in pixels.
fn side(pen: Stroke, scaling: f32) -> f32 {
    (pen.width * scaling).round().max(1.0)
}

/// `stretch` drawn as dots, `apart` points from the middle of one to the middle of the next. A level or an upright row lies on the pixels of the screen, of which `scaling` make a point, for the
/// painter leaves out some of the short level segments and moves others ([`seen`]).
pub(super) fn row(stretch: &Stretch, pen: Stroke, apart: f32, scaling: f32) -> Vec<Shape> {
    let around = Rect::from_points(&stretch.points);
    let is_upright = around.width() <= LEVEL;
    let on_pixels = !stretch.is_ring && has_pixels(scaling) && (is_upright || around.height() <= LEVEL);
    if on_pixels { vec![on_the_pixels(stretch, is_upright, pen, apart, scaling)] } else { along(stretch, pen, apart) }
}

/// A level row, or an `is_upright` one, as squares of whole pixels with whole pixels between them. A row that ends at a corner has a dot on the corner; what the length leaves over stands at its free
/// end, half at either end, or between two corners a pixel here and there from one dot to the next.
fn on_the_pixels(stretch: &Stretch, is_upright: bool, pen: Stroke, apart: f32, scaling: f32) -> Shape {
    let place = |p: Option<&Pos2>| p.map_or((0.0, 0.0), |p| if is_upright { (p.y * scaling, p.x * scaling) } else { (p.x * scaling, p.y * scaling) });
    let mut ends = [(place(stretch.points.first()), stretch.corners.0), (place(stretch.points.last()), stretch.corners.1)];
    if ends[0].0.0 > ends[1].0.0 {
        ends.swap(0, 1);
    }
    let [((from, across), is_first_corner), ((to, _), is_last_corner)] = ends;
    let side = side(pen, scaling);
    let past = |is_corner: bool| if is_corner { side / 2.0 } else { 0.0 };
    let (from, to) = (from - past(is_first_corner), to + past(is_last_corner));
    let room = (to - from - side).max(0.0);
    // As many steps as the pattern has, each made shorter to whole pixels, and one more where that leaves room for it.
    let asked = (room / (apart * scaling)).round().max(LEAST_MARKS.saturating_sub(1) as f32);
    let step = (room / asked).floor().max(side + 1.0);
    let steps = (room / step).floor();
    let left = room - steps * step;
    let (before, step) = match (is_first_corner, is_last_corner) {
        (true, true) => (0.0, room / steps.max(1.0)),
        (true, false) => (0.0, step),
        (false, true) => (left, step),
        (false, false) => (left / 2.0, step),
    };
    // Each dot is rounded from its own place, so that the one on a corner lies on the dot there of the stretch that comes next.
    let (first, top) = (from + before, on_a_pixel(across - side / 2.0));
    let mut squares = Mesh::default();
    // The line is no longer than the longest that is broken (`patterned`), and a step is a pixel at least.
    for k in 0..=steps as u32 {
        let at = on_a_pixel(first + k as f32 * step);
        let corner = if is_upright { pos2(top, at) } else { pos2(at, top) };
        squares.add_colored_rect(Rect::from_min_size(corner / scaling, Vec2::splat(side / scaling)), pen.color);
    }
    Shape::mesh(squares)
}

/// A row along a slanted line or a curve: each dot one piece, turned as the line runs there, from the one end to the other.
fn along(stretch: &Stretch, pen: Stroke, apart: f32) -> Vec<Shape> {
    let half = pen.width / 2.0;
    let past = |is_corner: bool| if is_corner { 0.0 } else { half };
    let long = length(&stretch.points);
    let (from, room) =
        if stretch.is_ring { (0.0, long) } else { (past(stretch.corners.0), long - past(stretch.corners.0) - past(stretch.corners.1)) };
    let steps = (room / apart).round().max(LEAST_MARKS.saturating_sub(usize::from(!stretch.is_ring)) as f32);
    let dots = if stretch.is_ring { steps } else { steps + 1.0 };
    let mut shapes = Vec::new();
    let (mut next, mut walked) = (0_u32, 0.0);
    for (a, b) in stretch.points.iter().zip(stretch.points.iter().skip(1)) {
        let piece = a.distance(*b);
        let way = (*b - *a).normalized() * half;
        // The rounding of the sums must not lose the last dot.
        while (next as f32) < dots && from + next as f32 * room / steps <= walked + piece + half * 0.1 {
            let middle = *a + (*b - *a).normalized() * (from + next as f32 * room / steps - walked);
            shapes.push(Shape::line(vec![middle - way, middle + way], pen));
            next = next.saturating_add(1);
        }
        walked += piece;
    }
    shapes
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/tile_ends/dots/tests.rs"]
mod tests;

//! The strokes of the pen along one path (Strokes): each runs through one to four sides, or all the
//! sides of a path with line ends, and its control points are the points of those sides, each moved by the next two numbers of the shape.

use kurbo::{Point, Vec2};

use super::numbers::Numbers;
use super::side::Side;

/// The most sides of one stroke.
const MOST_SIDES: usize = 4;

/// The control points of one stroke, for the line and for the outline of the fill.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Stroke {
    pub line: Vec<Point>,
    pub fill: Vec<Point>,
}

/// How far the points move: `SketchLineChange` and `SketchFillChange`, in inches of the drawing.
#[derive(Clone, Copy, Debug)]
pub(super) struct Change {
    pub line: f64,
    pub fill: f64,
}

/// The strokes of the path of `sides`, drawing the shape's numbers from `numbers`. A stroke never runs over the end of the path. The fill's
/// numbers are a copy taken after the line's points of a stroke, so they move nothing of the line's; its stroke starts where the one before
/// it ended, so that the outline stays in one piece. A path with line ends at it (`headed`) is one stroke, however many sides it has.
pub(super) fn of_path(sides: &[Side], numbers: &mut Numbers, change: Change, headed: bool) -> Vec<Stroke> {
    let mut out: Vec<Stroke> = Vec::new();
    let mut rest = sides;
    while !rest.is_empty() {
        let taken = sides_of_stroke(numbers, rest.len(), headed);
        let (group, after) = rest.split_at(taken);
        let line = points_of(group, numbers, change.line);
        let mut copy = *numbers;
        copy.draw();
        let mut fill = points_of(group, &mut copy, change.fill);
        if let (Some(end), Some(first)) = (out.last().and_then(|s| s.fill.last().copied()), fill.first_mut()) {
            *first = end;
        }
        out.push(Stroke { line, fill });
        rest = after;
    }
    out
}

/// The numbers that the strokes of the path of `sides` draw, without their points: for a path that nothing draws, whose numbers go by all the
/// same.
pub(super) fn pass_over(sides: &[Side], numbers: &mut Numbers, headed: bool) {
    let mut rest = sides;
    while !rest.is_empty() {
        let (group, after) = rest.split_at(sides_of_stroke(numbers, rest.len(), headed));
        numbers.skip(group.iter().map(|side| 2 * (side.steps as u64 + 1)).sum());
        rest = after;
    }
}

/// How many of the `left` sides the next stroke takes: a number is drawn and not used, then one to four by the next. A `headed` path draws
/// only the first and takes them all.
pub(super) fn sides_of_stroke(numbers: &mut Numbers, left: usize, headed: bool) -> usize {
    numbers.draw();
    if headed {
        return left;
    }
    // One to four, which a `usize` holds.
    (1 + numbers.draw() as usize % MOST_SIDES).min(left)
}

/// The control points of one stroke through `group`, each moved by at most `change` over the steps of its side. The point where two sides
/// meet is the last of the side before: the first of the next draws its numbers and is left out.
fn points_of(group: &[Side], numbers: &mut Numbers, change: f64) -> Vec<Point> {
    let mut out = Vec::with_capacity(group.iter().map(|side| side.steps + 1).sum());
    for (j, side) in group.iter().enumerate() {
        for i in 0..=side.steps {
            let distance = f64::from(numbers.draw() % 101) / 100.0;
            let (sin, cos) = f64::from(numbers.draw() % 360).to_radians().sin_cos();
            if j > 0 && i == 0 {
                continue;
            }
            out.push(side.point(i) + Vec2::new(cos, sin) * (distance * change / side.steps.max(1) as f64));
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/effects/sketch/strokes/tests.rs"]
mod tests;

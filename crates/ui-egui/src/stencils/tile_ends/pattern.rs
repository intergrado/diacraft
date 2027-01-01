//! The pattern of a tile's line: the marks and gaps of the table, as large as gives every straight stretch of the line its dashes.

use egui::{Pos2, Shape, Stroke};

use super::dots::{self, is_dot, is_dotted};
use super::stretch::{Stretch, length, stretches};
use crate::window::widgets::closed_outline::closed_outline;

/// How long a mark of a pattern is, in line weights as the table gives it, in the tile's pen widths (a pattern of the page, drawn on a figure a fifth of its size).
const DASH_SCALE: f32 = 0.75;
/// The longest a line is broken into dashes, in points: a frame that is dragged stays broken until it is about a thousand points wide.
const MOST_BROKEN: f32 = 4_000.0;
/// The least marks a stretch of a line is broken into: fewer are specks that show no line.
pub(super) const LEAST_MARKS: usize = 4;
/// The least share of the table's lengths that the marks and the gaps are made smaller to, so that a stretch gets that many.
const LEAST_SHARE: f32 = 0.3;
/// The least gap that is seen as one, in points, and the shortest dash that is no dot, in pen widths.
const LEAST_GAP: f32 = 1.5;
const LEAST_DASH: f32 = 1.5;

/// The marks and gaps of the line patterns 2 to 23, in line weights: marks and gaps alternate, and a mark of 0 or 1 is a dot ([`is_dot`]).
const PATTERNS: [&[u8]; 22] = [
    &[7, 5],
    &[0, 5],
    &[7, 5, 0, 5],
    &[7, 5, 0, 5, 0, 5],
    &[7, 5, 7, 5, 0, 5],
    &[19, 5, 7, 5],
    &[19, 5, 7, 5, 7, 5],
    &[3, 3],
    &[0, 3],
    &[3, 3, 0, 3],
    &[3, 3, 0, 3, 0, 3],
    &[3, 3, 3, 3, 0, 3],
    &[9, 3, 3, 3],
    &[9, 3, 3, 3, 3, 3],
    &[15, 9],
    &[0, 9],
    &[15, 9, 0, 9],
    &[15, 9, 0, 9, 0, 9],
    &[15, 9, 15, 9, 0, 9],
    &[39, 9, 15, 9],
    &[39, 9, 15, 9, 15, 9],
    &[1, 2],
];

/// The marks and gaps of a table, in the lengths a pen gives them.
struct Pattern<'a> {
    table: &'a [u8],
    pen: Stroke,
    /// The pixels of the screen to a point.
    scaling: f32,
}

impl Pattern<'_> {
    /// How long a line weight of the table is.
    fn unit(&self) -> f32 {
        self.pen.width * DASH_SCALE
    }

    /// The least times the table is gone through on a stretch. One with two ends has the first mark once more at its end, so that both its corners are drawn.
    fn least_rounds(&self, is_ring: bool) -> usize {
        let marks = (self.table.len() / 2).max(1);
        if is_ring { LEAST_MARKS.div_ceil(marks) } else { LEAST_MARKS.saturating_sub(1).div_ceil(marks) }
    }

    /// The share of the table's lengths at which `rounds` of it fill a stretch `long` points long. A dot is a pen long at every share.
    fn share(&self, long: f32, rounds: usize, is_ring: bool) -> f32 {
        let rounds = rounds as f32;
        let dots = self.table.iter().step_by(2).filter(|mark| is_dot(**mark)).count() as f32;
        // A gap is longer than a dot in every table.
        let round: f32 = self.table.iter().filter(|n| !is_dot(**n)).map(|n| f32::from(*n)).sum();
        let last = self.table.first().copied().filter(|_| !is_ring);
        let last_dot = if last.is_some_and(is_dot) { 1.0 } else { 0.0 };
        let last_dash = last.filter(|mark| !is_dot(*mark)).map_or(0.0, f32::from);
        (long - (rounds * dots + last_dot) * self.pen.width) / ((rounds * round + last_dash) * self.unit())
    }

    /// The share of the table's lengths, 1 at most, that `stretch` is broken at; `None` where it is drawn whole.
    fn share_of(&self, stretch: &Stretch) -> Option<f32> {
        let least = |n: &u8, least: f32| if is_dot(*n) { 0.0 } else { (least / (f32::from(*n) * self.unit())).min(1.0) };
        let marks = self.table.iter().step_by(2).map(|n| least(n, LEAST_DASH * self.pen.width));
        let gaps = self.table.iter().skip(1).step_by(2).map(|n| least(n, LEAST_GAP));
        let share = self.share(length(&stretch.points), self.least_rounds(stretch.is_ring), stretch.is_ring);
        (share >= marks.chain(gaps).fold(LEAST_SHARE, f32::max)).then_some(share.min(1.0))
    }

    /// The shapes `line` is drawn as.
    fn draw(&self, line: Vec<Pos2>) -> Vec<Shape> {
        let (stretches, is_closed) = stretches(&line);
        let mut shares: Vec<(Stretch, bool)> = Vec::with_capacity(stretches.len());
        let mut share = f32::INFINITY;
        for stretch in stretches {
            let own = self.share_of(&stretch);
            share = own.map_or(share, |own| share.min(own));
            shares.push((stretch, own.is_some()));
        }
        let all = shares.iter().all(|(_, is_broken)| *is_broken);
        if !share.is_finite() {
            return vec![whole(line, self.pen)];
        }
        if all && share >= 1.0 && !is_dotted(self.table) {
            return self.lay(&line, 1.0);
        }
        // The whole stretches beside one another are one line, also over the place where a ring begins.
        if let Some(first) = shares.iter().position(|(_, is_broken)| *is_broken).filter(|_| is_closed) {
            shares.rotate_left(first);
        }
        let mut shapes = Vec::new();
        let mut beside: Vec<Pos2> = Vec::new();
        for (stretch, is_broken) in shares {
            if !is_broken {
                beside.extend(stretch.points.into_iter().skip(usize::from(!beside.is_empty())));
                continue;
            }
            if !beside.is_empty() {
                shapes.push(Shape::line(std::mem::take(&mut beside), self.pen));
            }
            shapes.extend(self.fit(&stretch, share));
        }
        if !beside.is_empty() {
            shapes.push(Shape::line(beside, self.pen));
        }
        shapes
    }

    /// How long the mark `n` of the table is at `share` of its lengths.
    fn mark(&self, n: u8, share: f32) -> f32 {
        if is_dot(n) { self.pen.width } else { f32::from(n) * self.unit() * share }
    }

    /// `stretch` broken at about `share` of the table's lengths, and so that the marks end where it ends.
    fn fit(&self, stretch: &Stretch, share: f32) -> Vec<Shape> {
        if let [_, gap] = self.table
            && is_dotted(self.table)
        {
            return dots::row(stretch, self.pen, self.pen.width + f32::from(*gap) * self.unit() * share, self.scaling);
        }
        let long = length(&stretch.points);
        let gaps: f32 = self.table.iter().skip(1).step_by(2).map(|n| f32::from(*n) * self.unit() * share).sum();
        let round = gaps + self.table.iter().step_by(2).map(|n| self.mark(*n, share)).sum::<f32>();
        let last = if stretch.is_ring { 0.0 } else { self.table.first().map_or(0.0, |n| self.mark(*n, share)) };
        // The lengths are finite and above 0 (`patterned`), and a round is longer than a point.
        let rounds = (((long - last) / round).round().clamp(0.0, MOST_BROKEN) as usize).max(self.least_rounds(stretch.is_ring));
        self.lay(&stretch.points, self.share(long, rounds, stretch.is_ring))
    }

    /// `points` broken from their beginning on, at `share` of the table's lengths.
    fn lay(&self, points: &[Pos2], share: f32) -> Vec<Shape> {
        let marks: Vec<f32> = self.table.iter().step_by(2).map(|n| self.mark(*n, share)).collect();
        let gaps: Vec<f32> = self.table.iter().skip(1).step_by(2).map(|n| f32::from(*n) * self.unit() * share).collect();
        let shapes = Shape::dashed_line_with_offset(points, self.pen, &marks, &gaps, 0.0);
        let has_dots = self.table.iter().step_by(2).any(|mark| is_dot(*mark));
        if has_dots { shapes.into_iter().map(|mark| dots::seen(mark, self.scaling)).collect() } else { shapes }
    }
}

/// The marks and gaps of a pattern number, in line weights; `None` for a solid line (1, 0, and a number that is none of the table's).
pub(crate) fn dashes(pattern: u8) -> Option<&'static [u8]> {
    pattern.checked_sub(2).and_then(|k| PATTERNS.get(usize::from(k))).copied()
}

/// A line, given as the `pieces` it is drawn as, drawn as the pattern says: a dash is as long as the table's mark times [`DASH_SCALE`] pens, and a dot is a pen long. On a level or an upright
/// stretch the dots are whole pixels of the screen, of which `scaling` make a point. **Each straight stretch of it, and a curve all along, has [`LEAST_MARKS`] marks at least**: the marks and gaps
/// are made smaller for that, down to what the eye still tells apart, and a stretch too short for them is drawn whole. **A line whose pieces are longer than [`MOST_BROKEN`] together is drawn
/// whole**: a file's line may run as far out of the tile as it likes and have as many pieces, and each dash is a shape of its own.
pub(crate) fn patterned(pieces: Vec<Vec<Pos2>>, pen: Stroke, table: &[u8], scaling: f32) -> Vec<Shape> {
    let long: f32 = pieces.iter().map(|piece| length(piece)).sum();
    let is_broken = long.is_finite() && long <= MOST_BROKEN && pen.width.is_finite() && pen.width > 0.0;
    let pattern = Pattern { table, pen, scaling };
    pieces.into_iter().flat_map(|piece| if is_broken { pattern.draw(piece) } else { vec![whole(piece, pen)] }).collect()
}

/// Whether a line drawn with a pen `pen` wide has a stretch that is long enough for the marks of `table`.
pub(crate) fn is_broken(line: &[Pos2], pen: f32, table: &[u8]) -> bool {
    let pattern = Pattern { table, pen: Stroke { width: pen, ..Stroke::NONE }, scaling: 1.0 };
    stretches(line).0.iter().any(|stretch| pattern.share_of(stretch).is_some())
}

/// A line that is not broken: a closed one has a corner where it begins too.
fn whole(points: Vec<Pos2>, pen: Stroke) -> Shape {
    if points.len() > 3 && points.first() == points.last() { closed_outline(points, pen) } else { Shape::line(points, pen) }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/tile_ends/pattern/tests.rs"]
mod tests;

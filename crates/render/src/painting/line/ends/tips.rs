//! Where the line ends of a path may sit.

use std::collections::HashSet;

use kurbo::{Affine, Point};

use super::OpenEnds;

/// How near a line's end lies to a point of [`Tips`] to be that point: the side of the squares the points are kept by.
const SAME: f64 = 1.0e-6;

/// The places where a path's own open lines begin and end. A sketch breaks such a path into strokes, whose other ends take no mark, and a
/// closed outline into open strokes, which take none at all.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Tips {
    begins: Vec<Point>,
    ends: Vec<Point>,
    /// The squares that hold a point, so that a point is found at once however many tips there are and wherever they lie.
    begin_squares: HashSet<(i64, i64)>,
    end_squares: HashSet<(i64, i64)>,
}

impl Tips {
    /// The tips at these starts and ends of lines.
    pub(crate) fn new(begins: Vec<Point>, ends: Vec<Point>) -> Tips {
        let begin_squares = begins.iter().map(|&p| square(p)).collect();
        let end_squares = ends.iter().map(|&p| square(p)).collect();
        Tips { begins, ends, begin_squares, end_squares }
    }

    /// The same tips in another frame.
    pub(crate) fn placed(&self, to: Affine) -> Tips {
        Tips::new(self.begins.iter().map(|&p| to * p).collect(), self.ends.iter().map(|&p| to * p).collect())
    }

    /// Whether the open line `open` takes a mark at all.
    pub(in crate::painting::line) fn takes(&self, open: &OpenEnds) -> bool {
        self.begins_at(open.begin) || self.ends_at(open.end)
    }

    /// Whether a line that begins at `at` takes the mark of a beginning.
    pub(super) fn begins_at(&self, at: Point) -> bool {
        holds(&self.begin_squares, at)
    }

    /// Whether a line that ends at `at` takes the mark of an end.
    pub(super) fn ends_at(&self, at: Point) -> bool {
        holds(&self.end_squares, at)
    }
}

/// The square of side [`SAME`] that `p` lies in. A coordinate past what an `i64` holds is held to it.
fn square(p: Point) -> (i64, i64) {
    ((p.x / SAME).floor() as i64, (p.y / SAME).floor() as i64)
}

/// Whether a point lies in the square of `at` or in one of the eight around it.
fn holds(squares: &HashSet<(i64, i64)>, at: Point) -> bool {
    let (x, y) = square(at);
    (-1..=1).any(|i| (-1..=1).any(|j| squares.contains(&(x.saturating_add(i), y.saturating_add(j)))))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/line/ends/tips/tests.rs"]
mod tests;

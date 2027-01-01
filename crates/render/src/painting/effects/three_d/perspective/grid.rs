//! The grid a picture on a face seen in perspective is drawn in (`shape-effects.md`).
//!
//! A target draws a picture through a straight map, which a perspective is not. Each cell of the grid goes through the straight map that fits its own four corners best, and is cut to the
//! cell grown by half a pixel, so that no seam shows between two. The grid is as fine as the error needs: no corner, middle of a side or middle of a cell that shows is half a pixel from
//! where the face has it. One that shows in part and would need more than the finest grid is divided over the part that shows.

use kurbo::{Affine, BezPath, Point, Rect};

use crate::frames::par::record::touches;
use crate::painting::target::ImageCell;

use super::{Homography, push_polygon};

/// The most cells along a side of a grid.
const MAX_SIDE: usize = 32;

/// The farthest a cell's straight map puts a point from its place, in the target's pixels.
const SLACK: f64 = 0.5;

/// How far a cell is grown past its edges, in the target's units.
const GROWN: f64 = 0.5;

/// The cells along a side of the grid the part that shows is looked for in, and how often it is looked for again in the part that was found.
const COARSE: usize = 8;
const ROUNDS: usize = 8;

/// A picture on a face seen in perspective, and the target that shows it.
pub(crate) struct Grid<'a> {
    /// The picture's pixels (y down) to the flat page, in paper inches.
    pub flat: Affine,
    /// The flat page to where the face is seen.
    pub warp: &'a Homography,
    /// Paper inches to the target's units, and what of them the target shows.
    pub to_px: Affine,
    pub view: Rect,
    /// The target's pixels to one of its units.
    pub fine: f64,
}

impl Grid<'_> {
    /// The cells that show of `part` of the picture, in its pixels. `None` where the finest grid is not fine enough.
    pub(crate) fn cells(&self, part: Rect) -> Option<Vec<ImageCell>> {
        self.divided(part).or_else(|| self.shown(part).and_then(|part| self.divided(part)))
    }

    /// `part` in the coarsest grid that is fine enough for the target's pixels, or in the finest there is where that is fine enough for its units.
    fn divided(&self, part: Rect) -> Option<Vec<ImageCell>> {
        let wanted = SLACK / self.fine.max(1.0);
        let mut side = 1;
        loop {
            let fits: Vec<(Rect, Affine, f64)> = pieces(part, side).filter(|piece| self.shows(*piece)).map(|piece| self.fit(piece)).collect();
            let worst = fits.iter().map(|(_, _, off)| *off).fold(0.0, f64::max);
            if worst <= wanted || (side == MAX_SIDE && worst <= SLACK) {
                return Some(fits.into_iter().map(|(part, place, _)| ImageCell { part, cut: self.cut(part, place), place }).collect());
            }
            if side == MAX_SIDE {
                return None;
            }
            // The error goes with the square of a cell's size. A cast of what is no number, or too large, is held to the finest.
            side = ((side as f64 * (worst / wanted).sqrt()).ceil() as usize).clamp(side + 1, MAX_SIDE);
        }
    }

    /// The part of `part` that shows, to within a cell of a coarse grid; `None` where nothing does.
    fn shown(&self, mut part: Rect) -> Option<Rect> {
        for _ in 0..ROUNDS {
            let seen = pieces(part, COARSE).filter(|piece| self.shows(*piece)).reduce(|a, b| a.union(b))?;
            if seen == part {
                break;
            }
            part = seen;
        }
        Some(part)
    }

    /// Where the point `p` of the picture is seen, on paper.
    fn seen(&self, p: Point) -> Point {
        self.warp.apply(self.flat * p)
    }

    /// Whether a pixel of the target can show some of `piece`.
    fn shows(&self, piece: Rect) -> bool {
        let [a, b, c, d] = corners(piece).map(|p| self.to_px * self.seen(p));
        touches(&Rect::from_points(a, b).union(Rect::from_points(c, d)).inflate(1.0, 1.0), &self.view)
    }

    /// `piece` with the straight map that fits its four corners best, and the farthest that map puts a corner, the middle of a side or the middle from its place, in the target's units.
    fn fit(&self, piece: Rect) -> (Rect, Affine, f64) {
        let [a, b, c, d] = corners(piece).map(|p| self.seen(p).to_vec2());
        let across = (b - a + (d - c)) / (2.0 * piece.width());
        let down = (c - a + (d - b)) / (2.0 * piece.height());
        let origin = (a + b + c + d) / 4.0 - across * piece.center().x - down * piece.center().y;
        let place = Affine::new([across.x, across.y, down.x, down.y, origin.x, origin.y]);
        let column = |x: f64| [piece.y0, piece.center().y, piece.y1].map(|y| Point::new(x, y));
        let off = [piece.x0, piece.center().x, piece.x1].into_iter().flat_map(column).map(|p| {
            let off = (self.to_px * (place * p)).distance(self.to_px * self.seen(p));
            // What is no number is no fit, and the largest of numbers would pass it over.
            if off.is_nan() { f64::INFINITY } else { off }
        });
        (piece, place, off.fold(0.0, f64::max))
    }

    /// What the cell of `piece`, which `place` puts on paper, is cut to: the piece grown by half a pixel on every side, and by no more than itself.
    fn cut(&self, piece: Rect, place: Affine) -> BezPath {
        let [ax, ay, dx, dy, ..] = (self.to_px * place).as_coeffs();
        // The pixels of the picture to a unit of the target, square to the sides that run down and to those that run across.
        let area = (ax * dy - ay * dx).abs();
        let grown = |along: f64, size: f64| {
            let by = GROWN * along / area;
            if by.is_finite() { by.min(size) } else { size }
        };
        let [a, b, c, d] = corners(piece.inflate(grown(dx.hypot(dy), piece.width()), grown(ax.hypot(ay), piece.height()))).map(|p| self.seen(p));
        let mut cut = BezPath::new();
        push_polygon(&mut cut, &[a, b, d, c]);
        cut
    }
}

/// The corners of `piece`: the two of its first row, left and right, then the two of its last.
fn corners(piece: Rect) -> [Point; 4] {
    [(piece.x0, piece.y0), (piece.x1, piece.y0), (piece.x0, piece.y1), (piece.x1, piece.y1)].map(Point::from)
}

/// `part` divided into `side` by `side` pieces. Two that lie side by side share the numbers of their edge.
fn pieces(part: Rect, side: usize) -> impl Iterator<Item = Rect> {
    let at = move |i: usize| i as f64 / side as f64;
    let (x, y) = (move |i: usize| part.x0 + part.width() * at(i), move |i: usize| part.y0 + part.height() * at(i));
    (0..side).flat_map(move |row| (0..side).map(move |column| Rect::new(x(column), y(row), x(column + 1), y(row + 1))))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/render/src/painting/effects/three_d/perspective/grid/tests.rs"]
mod tests;

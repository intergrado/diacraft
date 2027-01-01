//! A master's outline for its tile: points in a box `aspect.0` by `aspect.1` with the longer side 1 (y up), the closed paths with the triangles that fill them, and the open ones.

use std::sync::Arc;

use diacraft_engine::stencil::store::LinePicture;
use egui::{Pos2, Rect, pos2};

use super::Accents;
use super::tile_art::MARGIN;
use crate::edit::geom::{P, distance, union};
use crate::window::icons::Base;

/// How many times longer than its frame the box of all that a figure draws may be before a line that reaches out alone is cut: past it the shape itself would be drawn at
/// less than a third of its size in a tile (the leader line of an evidence marker, which runs to a point on the page, and the line of a lifeline).
const MOST_OUT: f64 = 3.0;
/// The least share of the longer side of its frame that a figure takes up for its picture to be the frame: of less, some eleven points of a tile, little can be made out.
const LEAST_IN: f64 = 0.35;
/// How much of a line that is cut the picture shows at least, as a share of the frame's longer side.
const LEAST_RUN: f64 = 0.22;
/// The gap between two dashes of a line that is drawn as its dashes, at most, as a share of the frame's longer side.
const GAP: f64 = 0.25;
/// How far outside its frame a point may stand and still count as inside it: the rounding of the arithmetic.
const ON_FRAME: f64 = 1.0e-6;

/// A master's outline for its tile: points in a box `aspect.0` by `aspect.1` with the longer side 1 (y up), the closed paths with the
/// triangles that fill them, and the open ones.
#[derive(Debug, Default, PartialEq)]
pub struct Figure {
    pub aspect: (f64, f64),
    pub areas: Vec<(Vec<P>, Vec<[usize; 3]>)>,
    /// The points that the triangles of each area index, where its fill needed corners that are not in its ring: in the order of `areas`, and empty where the ring's own points serve.
    pub fill_points: Vec<Vec<P>>,
    pub lines: Vec<Vec<P>>,
    /// Avoid acute miter spikes in the tiny Four-Way Arrow preview. The contour is unchanged.
    pub separate_strokes: bool,
    /// The line pattern `lines` are drawn with (`tile_ends::dashes`): 1 solid, 2 to 23 the table's.
    pub pattern: u8,
    /// The solid marks of a one-dimensional master's line ends: closed polygons, filled with ink, with the triangles that fill them.
    pub fills: Vec<(Vec<P>, Vec<[usize; 3]>)>,
    /// Its hollow and open marks, as polylines, always drawn whole (a hollow one repeats its first point at its end).
    pub marks: Vec<Vec<P>>,
    /// What it shows beyond its outlines: solid parts, broken lines, letters.
    pub accents: Accents,
}

/// What a tile shows.
#[derive(Clone, Debug)]
pub enum Art {
    /// A figure drawn in code.
    Icon(Base),
    /// The master's own outline.
    Outline(Arc<Figure>),
    /// The line that a pattern of dashes and dots makes, across the tile.
    Line(Arc<LinePicture>),
    /// A box of the master's default size, for a master whose outline could not be read.
    Box(f64, f64),
    /// The master's icon, a texture of this size in pixels.
    Image(egui::TextureId, (f32, f32)),
}

impl Figure {
    /// Whether it draws anything but words.
    pub(crate) fn has_outline(&self) -> bool {
        !self.areas.is_empty() || !self.lines.is_empty()
    }

    /// The points that the triangles of the area `at` index, and those triangles: the corners the fill added where the ring crossed itself, else the ring's own points.
    pub(crate) fn area_fill(&self, at: usize) -> Option<(&[P], &[[usize; 3]])> {
        let (ring, triangles) = self.areas.get(at)?;
        let points = self.fill_points.get(at).filter(|points| !points.is_empty()).map_or(ring.as_slice(), Vec::as_slice);
        Some((points, triangles))
    }

    /// Where a picture that shows the figure in `square` puts it: the place on the screen of its point `(0, 0)` and the length of one of its units. What the figure shows
    /// ([`Figure::shown`]) stands in the middle of the square, its longer side the square's side, and y runs up.
    pub(crate) fn placed_in(&self, square: Rect) -> (Pos2, f64) {
        let (lo, (w, h)) = self.shown();
        let scale = f64::from(square.width()) / w.max(h);
        (pos2(square.center().x - ((lo.0 + w / 2.0) * scale) as f32, square.center().y + ((lo.1 + h / 2.0) * scale) as f32), scale)
    }

    /// The part of the figure that its picture shows: the lower left corner and the size of a box, in the units of its points. **It is the frame, `0` to `aspect`, while all
    /// that is drawn stands inside it** and takes up [`LEAST_IN`] of it at least. Else it is the box of all that is drawn, so that nothing runs out of the picture and nothing is a
    /// speck in it (a check box, whose words the tile leaves out). Where that box is more than [`MOST_OUT`] times as long as the frame and only an open line reaches so far, the picture
    /// cuts the line ([`Figure::cut_box`]). Of a letter with a small stroke at it the frame is the box of both.
    pub(crate) fn shown(&self) -> (P, P) {
        let frame = ((0.0, 0.0), self.aspect);
        let solid = || self.areas.iter().chain(&self.fills).flat_map(|(points, _)| points).chain(self.marks.iter().flatten());
        let Some(all) = bounds(solid().chain(self.lines.iter().flatten())) else { return frame };
        let (lo, hi) = all;
        let inside = lo.0 >= -ON_FRAME && lo.1 >= -ON_FRAME && hi.0 <= self.aspect.0 + ON_FRAME && hi.1 <= self.aspect.1 + ON_FRAME;
        // The frame's longer side is 1.
        let longest = longer_side(all);
        let is_lettered = self.areas.is_empty() && !self.accents.words.is_empty();
        if (inside && (longest >= LEAST_IN || is_lettered)) || !(longest.is_finite() && longest > 1.0e-6) {
            return frame;
        }
        let shape = bounds(solid().chain([&(0.0, 0.0), &self.aspect])).filter(|shape| longest > MOST_OUT && longer_side(*shape) <= MOST_OUT);
        let (lo, hi) = shape.and_then(|shape| self.cut_box(shape)).unwrap_or(all);
        (lo, (hi.0 - lo.0, hi.1 - lo.1))
    }

    /// The box of a figure whose picture cuts a line: `shape`, the box of its frame and its closed parts, with every line that stays by it. **The picture cuts nothing but the lines that reach
    /// farther than [`MOST_OUT`], at their far ends**, and shows the first [`LEAST_RUN`] of each. A line that is drawn as its dashes is one line ([`Figure::strands`]). `None` where the far lines are
    /// the shape, and nothing is cut: without them less than [`LEAST_IN`] of the frame is drawn (a piece of a pattern, whose frame is a speck on it).
    fn cut_box(&self, shape: (P, P)) -> Option<(P, P)> {
        let (far, near): (Vec<Vec<P>>, Vec<Vec<P>>) =
            self.strands().into_iter().partition(|line| bounds(line.iter()).is_some_and(|own| longer_side(union(shape, own)) > MOST_OUT));
        let solid = self.areas.iter().chain(&self.fills).flat_map(|(points, _)| points).chain(self.marks.iter().flatten());
        bounds(solid.chain(near.iter().flatten())).filter(|drawn| longer_side(*drawn) >= LEAST_IN)?;
        let near = bounds(near.iter().flatten()).map_or(shape, |near| union(shape, near));
        let middle = ((near.0.0 + near.1.0) / 2.0, (near.0.1 + near.1.1) / 2.0);
        // The picture is a square with a margin, in which a line that is cut is seen too.
        let half = longer_side(near) / 2.0 / (1.0 - 2.0 * f64::from(MARGIN));
        let is_shown = |p: &P| (p.0 - middle.0).abs() <= half && (p.1 - middle.1).abs() <= half;
        // A line that begins far away as well is not seen at all.
        let with = |found: (P, P), end: P| union(found, (end, end));
        let runs = far.iter().filter_map(|line| run_from(line, middle));
        Some(runs.filter(|end| !is_shown(end) && longer_side(with(near, *end)) <= MOST_OUT).fold(near, with))
    }

    /// The open lines, where one that goes on straight after a gap of less than [`GAP`] is one with the line before it: a lifeline that is drawn as its dashes.
    fn strands(&self) -> Vec<Vec<P>> {
        let mut strands: Vec<Vec<P>> = Vec::with_capacity(self.lines.len());
        for line in &self.lines {
            match strands.last_mut() {
                Some(before) if goes_on(before, line) => before.extend(line),
                _ => strands.push(line.clone()),
            }
        }
        strands
    }

    /// About how many bytes its points and triangles take: what the window's cache of figures charges for it (`cache`).
    pub fn held_bytes(&self) -> usize {
        let filled = |parts: &[(Vec<P>, Vec<[usize; 3]>)]| {
            parts.iter().map(|(p, t)| p.len() * size_of::<P>() + t.len() * size_of::<[usize; 3]>()).fold(0_usize, usize::saturating_add)
        };
        let stroked = |parts: &[Vec<P>]| parts.iter().map(|p| p.len() * size_of::<P>()).fold(0_usize, usize::saturating_add);
        [filled(&self.areas), stroked(&self.lines), filled(&self.fills), stroked(&self.fill_points), stroked(&self.marks), self.accents.held_bytes()]
            .into_iter()
            .fold(size_of::<Figure>(), usize::saturating_add)
    }
}

/// The longer side of a box, given by two corners.
fn longer_side((lo, hi): (P, P)) -> f64 {
    (hi.0 - lo.0).max(hi.1 - lo.1)
}

/// Whether `line` goes on straight where `before` ends, after a gap of less than [`GAP`].
fn goes_on(before: &[P], line: &[P]) -> bool {
    let ((Some(from), Some(end)), (Some(start), Some(next))) = ((before.iter().nth_back(1), before.last()), (line.first(), line.get(1))) else {
        return false;
    };
    let way = |a: &P, b: &P| (b.0 - a.0, b.1 - a.1);
    let (own, gap) = (way(from, end), way(end, start));
    // No more than a hundredth of a turn to either side.
    let is_along = |v: P| (own.0 * v.1 - own.1 * v.0).abs() <= 0.06 * (own.0 * v.0 + own.1 * v.1);
    distance(*end, *start) < GAP && is_along(gap) && is_along(way(start, next))
}

/// The place [`LEAST_RUN`] along `line` from the end of it that is nearer to `middle`.
fn run_from(line: &[P], middle: P) -> Option<P> {
    let (first, last) = (line.first()?, line.last()?);
    let mut points: Vec<P> = line.to_vec();
    if distance(*last, middle) < distance(*first, middle) {
        points.reverse();
    }
    let mut left = LEAST_RUN;
    for (a, b) in points.iter().zip(points.iter().skip(1)) {
        let step = distance(*a, *b);
        if step >= left {
            return Some((a.0 + (b.0 - a.0) * left / step, a.1 + (b.1 - a.1) * left / step));
        }
        left -= step;
    }
    points.last().copied()
}

/// The lower left and the upper right corner of the box of `points`; `None` for none.
fn bounds<'a>(points: impl Iterator<Item = &'a P>) -> Option<(P, P)> {
    points.fold(None, |found, p| {
        let (lo, hi) = found.unwrap_or((*p, *p));
        Some(((lo.0.min(p.0), lo.1.min(p.1)), (hi.0.max(p.0), hi.1.max(p.1))))
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/figure/tests.rs"]
mod tests;

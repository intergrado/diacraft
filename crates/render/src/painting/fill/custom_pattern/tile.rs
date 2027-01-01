//! A pattern master built: the box of its one top shape or the page of two or more, how big a unit of it is on paper, and its shapes.

use std::ops::Range;

use kurbo::{Affine, Join, Point, Rect, Size, Vec2};

use super::{NO_LENGTH_IN, Part, Tiling, Why};
use crate::frames::limits::{MAX_PATTERN_COPIES, MAX_PATTERN_PIECES, MAX_PICTURE_PIECES};
use crate::painting::line::dash::{MITRE_LIMIT, cap_and_join};

/// A pattern master built: the box of its one top shape or the page of two or more, how big a unit of it is on paper, and its shapes.
#[derive(Clone, Debug)]
pub(crate) struct Tile {
    /// The box that a fill repeats, in the master's drawing units: the box of its one top shape, or its page from (0, 0) for two or more, with a length on each side. Its lower-left corner is the tile's origin.
    pub cell: Rect,
    /// The middle of the box that the pattern is laid by, a side of no length counted as none: what one centred copy goes by. It is the middle of `cell` where both sides have a length.
    pub middle: Point,
    /// The box that a line pattern is laid by, that of the one top shape or the page of two or more: its width is one repeat and its middle lies on the line. It may have no height.
    pub frame: Rect,
    /// Paper inches to a drawing unit of the master (its page's `PageScale` over `DrawingScale`).
    pub own_scale: f64,
    pub parts: Vec<Part>,
    /// The box of the outlines of every part, in the tile's frame, their lines counted as having no thickness.
    pub reach: Rect,
    /// The rows of geometry built.
    pub rows: usize,
}

/// The first of the columns or the rows of copies, and how many there are.
type Run = (i64, i64);

impl Tile {
    /// The rows of geometry each copy draws: what the caps of copies count.
    pub(crate) fn rows_each(&self) -> usize {
        self.rows.max(1)
    }

    /// Paper inches to a unit of the tile: the master's own scale, or the page's for a pattern that scales with it.
    fn unit(&self, scaled: bool, page_scale: f64) -> f64 {
        if scaled { page_scale } else { self.own_scale }
    }

    /// The box of what a copy draws, in the tile's frame, with `unit` paper inches to a unit of it: [`Tile::reach`] with the thickness of each line round its outline, as far as its corners and
    /// ends go.
    fn drawn(&self, unit: f64) -> Rect {
        self.parts.iter().filter(|part| part.stroke_colour.is_some() && !part.stroke.is_empty()).fold(self.reach, |drawn, part| {
            // A mitre and the corner of a flat end lie farther out than half the thickness. A line of none is drawn as a hairline.
            let far = if cap_and_join(part.cap).1 == Join::Miter { MITRE_LIMIT } else { 1.0 };
            let round = (part.weight * far / 2.0).max(NO_LENGTH_IN) / unit;
            drawn.union(part.stroke.control_box().inflate(round, round))
        })
    }

    /// The copies of the tile that cover `fill_box` (the fill's box in the shape's own frame, drawing units), each as the transform of the tile's box to the shape's: repeated with the box's
    /// lower-left corner at the shape's origin, which for a page tile is the page's corner (0, 0), one with the box's middle on the fill's, or one filling the fill with the box. Only
    /// the copies that reach `view` (the part of the shape's frame the target shows) are made, at most [`MAX_PATTERN_COPIES`] and [`MAX_PATTERN_PIECES`] rows.
    pub(crate) fn fill_copies(
        &self,
        (tiling, scaled): (Tiling, bool),
        page_scale: f64,
        fill_box: Rect,
        view: Option<Rect>,
    ) -> Result<Vec<Affine>, Why> {
        let unit = self.unit(scaled, page_scale);
        let f = unit / page_scale;
        let (tw, th) = (self.cell.width() * f, self.cell.height() * f);
        if !(f.is_finite() && f > 0.0 && tw.is_finite() && th.is_finite() && tw > 0.0 && th > 0.0) {
            return Err(Why::Unusable);
        }
        let origin = self.cell.origin();
        match tiling {
            Tiling::Centre => {
                let (c, middle) = (fill_box.center(), self.middle);
                Ok(vec![Affine::translate((c.x - middle.x * f, c.y - middle.y * f)) * Affine::scale(f)])
            }
            Tiling::Stretch => {
                if fill_box.width() <= 0.0 || fill_box.height() <= 0.0 {
                    return Ok(Vec::new());
                }
                Ok(vec![
                    Affine::translate((fill_box.x0, fill_box.y0))
                        * Affine::scale_non_uniform(fill_box.width() / self.cell.width(), fill_box.height() / self.cell.height())
                        * Affine::translate((-origin.x, -origin.y)),
                ])
            }
            Tiling::Repeat => {
                let region = view.map_or(fill_box, |v| fill_box.intersect(v));
                if region.width() <= 0.0 || region.height() <= 0.0 {
                    return Ok(Vec::new());
                }
                let drawn = self.drawn(unit);
                let across = reaching((region.x0, region.x1), ((drawn.x0 - origin.x) * f, (drawn.x1 - origin.x) * f), tw);
                let up = reaching((region.y0, region.y1), ((drawn.y0 - origin.y) * f, (drawn.y1 - origin.y) * f), th);
                // A copy whose outlines begin where the fill ends is none, though half the thickness of a line on that side would lie in the fill.
                let past = (before(fill_box.x1, (self.reach.x0 - origin.x) * f, tw), before(fill_box.y1, (self.reach.y0 - origin.y) * f, th));
                let (cols, rws) = (across.start..across.end.min(past.0), up.start..up.end.min(past.1));
                let ((i0, nx), (j0, ny)) = counted(&cols, &rws, self.rows_each())?;
                let mut out = Vec::with_capacity(usize::try_from(nx * ny).unwrap_or(0));
                for j in j0..j0 + ny {
                    for i in i0..i0 + nx {
                        let x = i as f64 * tw - origin.x * f;
                        let y = j as f64 * th - origin.y * f;
                        out.push(Affine::translate((x, y)) * Affine::scale(f));
                    }
                }
                Ok(out)
            }
        }
    }

    /// The copies that a picture of the tile shows, whose lower-left corner is that of the tile's box and whose size is `shown` paper inches: the tile itself, and for one that repeats its neighbours
    /// too where they reach in, so that a line on a side of the box is whole where two pictures meet. The tile alone where they would draw more than [`MAX_PICTURE_PIECES`] rows.
    pub(crate) fn picture_copies(&self, tiling: Tiling, shown: Size) -> Vec<Affine> {
        // Who shows the picture of a centred copy puts its middle on the middle of the fill, so the middle of the shape stands there.
        let off = if tiling == Tiling::Centre { self.middle - self.cell.center() } else { Vec2::ZERO };
        let alone = vec![Affine::translate((-self.cell.x0 - off.x, -self.cell.y0 - off.y))];
        if tiling != Tiling::Repeat {
            return alone;
        }
        let everywhere = Rect::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::INFINITY);
        let shown = Rect::new(0.0, 0.0, shown.width / self.own_scale, shown.height / self.own_scale);
        let copies = self.fill_copies((tiling, false), self.own_scale, everywhere, Some(shown));
        copies.ok().filter(|copies| copies.len().saturating_mul(self.rows_each()) <= MAX_PICTURE_PIECES).unwrap_or(alone)
    }
}

/// The columns whose drawing reaches into the region from `lo` to `hi`, from the first to the one past the last: a copy at column i covers `i * step + near` to `i * step + far`, and one that only
/// touches the region is none. A region that lies between two drawings has none.
fn reaching((lo, hi): (f64, f64), (near, far): (f64, f64), step: f64) -> Range<f64> {
    ((lo - far) / step).floor() + 1.0..before(hi, near, step)
}

/// The one past the last column whose drawing, which starts at `near` of its copy, begins before `hi`.
fn before(hi: f64, near: f64, step: f64) -> f64 {
    ((hi - near) / step).ceil()
}

/// The first column and how many there are, and the same of the rows, for copies that each draw `rows_each` rows of geometry: at most [`MAX_PATTERN_COPIES`] and [`MAX_PATTERN_PIECES`] rows. With
/// no column there is no row, and the other way round, however many there would be.
fn counted(cols: &Range<f64>, rws: &Range<f64>, rows_each: usize) -> Result<(Run, Run), Why> {
    let (nx, ny) = (cols.end - cols.start, rws.end - rws.start);
    let copies = nx * ny;
    if !(copies.is_finite() && cols.start.abs() < 1.0e9 && rws.start.abs() < 1.0e9) {
        return Err(Why::Unusable);
    }
    if copies > MAX_PATTERN_COPIES as f64 || copies * rows_each as f64 > MAX_PATTERN_PIECES as f64 {
        return Err(Why::TooMany);
    }
    if nx <= 0.0 || ny <= 0.0 {
        return Ok(((0, 0), (0, 0)));
    }
    Ok(((cols.start as i64, nx as i64), (rws.start as i64, ny as i64)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/fill/custom_pattern/tile/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/render/src/painting/fill/custom_pattern/tile/kani_proofs.rs"]
mod kani_proofs;

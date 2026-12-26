//! A pattern master built: its page, how big a unit of it is on paper, and its shapes.

use kurbo::{Affine, Rect};

use super::{Part, Tiling, Why};
use crate::frames::limits::{MAX_PATTERN_COPIES, MAX_PATTERN_PIECES};

/// A pattern master built: its page, how big a unit of it is on paper, and its shapes.
#[derive(Clone, Debug)]
pub(crate) struct Tile {
    /// The master's page in its own drawing units.
    pub width: f64,
    pub height: f64,
    /// The box of the master's shapes, which a line pattern is laid by: its width is one repeat and its middle lies on the line.
    pub frame: Rect,
    /// Paper inches to a drawing unit of the master (its page's `PageScale` over `DrawingScale`).
    pub own_scale: f64,
    pub parts: Vec<Part>,
    /// The box of every part, in the tile's frame.
    pub reach: Rect,
    /// The rows of geometry built.
    pub rows: usize,
}

impl Tile {
    /// The rows of geometry each copy draws: what the caps of copies count.
    pub(crate) fn rows_each(&self) -> usize {
        self.rows.max(1)
    }

    /// Paper inches to a unit of the tile: the master's own scale, or the page's for a pattern that scales with it.
    fn unit(&self, scaled: bool, page_scale: f64) -> f64 {
        if scaled { page_scale } else { self.own_scale }
    }

    /// The copies of the tile that cover `fill_box` (the fill's box in the shape's own frame, drawing units), each as the transform of the tile's frame to the shape's: repeated from the shape's
    /// origin, one centred, or one stretched. Only the copies that reach `view` (the part of the shape's frame the target shows) are made, at most [`MAX_PATTERN_COPIES`] and
    /// [`MAX_PATTERN_PIECES`] rows.
    pub(crate) fn fill_copies(
        &self,
        (tiling, scaled): (Tiling, bool),
        page_scale: f64,
        fill_box: Rect,
        view: Option<Rect>,
    ) -> Result<Vec<Affine>, Why> {
        let f = self.unit(scaled, page_scale) / page_scale;
        let (tw, th) = (self.width * f, self.height * f);
        if !(f.is_finite() && f > 0.0 && tw.is_finite() && th.is_finite() && tw > 0.0 && th > 0.0) {
            return Err(Why::Unusable);
        }
        match tiling {
            Tiling::Centre => {
                let c = fill_box.center();
                Ok(vec![Affine::translate((c.x - tw / 2.0, c.y - th / 2.0)) * Affine::scale(f)])
            }
            Tiling::Stretch => {
                if fill_box.width() <= 0.0 || fill_box.height() <= 0.0 {
                    return Ok(Vec::new());
                }
                Ok(vec![
                    Affine::translate((fill_box.x0, fill_box.y0))
                        * Affine::scale_non_uniform(fill_box.width() / self.width, fill_box.height() / self.height),
                ])
            }
            Tiling::Repeat => {
                let region = view.map_or(fill_box, |v| fill_box.intersect(v));
                if region.width() <= 0.0 || region.height() <= 0.0 {
                    return Ok(Vec::new());
                }
                let reach = Rect::new(self.reach.x0 * f, self.reach.y0 * f, self.reach.x1 * f, self.reach.y1 * f);
                // A copy at column i covers i * tw + reach: the columns whose drawing reaches the region.
                let span = |lo: f64, hi: f64, near: f64, far: f64, step: f64| ((lo - far) / step).floor()..((hi - near) / step).ceil();
                let (cols, rws) = (span(region.x0, region.x1, reach.x0, reach.x1, tw), span(region.y0, region.y1, reach.y0, reach.y1, th));
                let (nx, ny) = (cols.end - cols.start, rws.end - rws.start);
                let copies = nx * ny;
                if !(copies.is_finite() && cols.start.abs() < 1.0e9 && rws.start.abs() < 1.0e9) {
                    return Err(Why::Unusable);
                }
                if copies > MAX_PATTERN_COPIES as f64 || copies * self.rows_each() as f64 > MAX_PATTERN_PIECES as f64 {
                    return Err(Why::TooMany);
                }
                let (i0, j0) = (cols.start as i64, rws.start as i64);
                let (nx, ny) = (nx.max(0.0) as i64, ny.max(0.0) as i64);
                let mut out = Vec::with_capacity(usize::try_from(nx * ny).unwrap_or(0));
                for j in j0..j0 + ny {
                    for i in i0..i0 + nx {
                        out.push(Affine::translate((i as f64 * tw, j as f64 * th)) * Affine::scale(f));
                    }
                }
                Ok(out)
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/fill/custom_pattern/tile/tests.rs"]
mod tests;

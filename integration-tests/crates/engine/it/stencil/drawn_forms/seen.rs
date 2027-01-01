//! What the page shows round a dropped master as a picture: the colour at a place of the shape's box.

use diacraft_geom::kurbo::{Affine, Point};
use diacraft_render::{Renderer, View};

use super::reading::Dropped;

/// Pixels to the inch of paper.
const PPI: f64 = 800.0;

/// How far the picture reaches beyond the box, in boxes.
const MARGIN: f64 = 1.0;

/// The picture round a shape.
pub(super) struct Seen {
    pixels: Vec<u8>,
    width: u32,
    height: u32,
    /// From paper inches to pixels.
    to_px: Affine,
    /// From shares of the box to paper inches.
    to_paper: Affine,
}

impl Seen {
    /// The page of `d`, whose scale is 1:`scale`, round its shape.
    pub(super) fn of(d: &Dropped, scale: f64) -> Seen {
        let to_paper = Affine::scale(scale.recip()) * d.to_page();
        let corners = [(-MARGIN, -MARGIN), (1.0 + MARGIN, -MARGIN), (-MARGIN, 1.0 + MARGIN), (1.0 + MARGIN, 1.0 + MARGIN)];
        let corners = corners.map(|(x, y)| to_paper * Point::new(x, y));
        let [left, low, right, high] =
            corners.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[a, b, c, d], p| {
                [a.min(p.x), b.min(p.y), c.max(p.x), d.max(p.y)]
            });
        let to_px = Affine::new([PPI, 0.0, 0.0, -PPI, -left * PPI, high * PPI]);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a few thousand pixels")]
        let view = View { to_px, width: ((right - left) * PPI).ceil() as u32, height: ((high - low) * PPI).ceil() as u32 };
        let picture = Renderer::new().render(d.s.document().unwrap(), 1, &view);
        assert!(picture.skipped.is_empty(), "{:?}", picture.skipped);
        Seen { pixels: picture.rgba_premul, width: picture.width, height: picture.height, to_px, to_paper }
    }

    /// The colour at the place `(x, y)` of the paper, in inches.
    pub(super) fn on_paper(&self, (x, y): (f64, f64)) -> [u8; 3] {
        let at = self.to_px * Point::new(x, y);
        assert!(at.x >= 0.0 && at.y >= 0.0 && at.x < f64::from(self.width) && at.y < f64::from(self.height), "({x}, {y}) is not in the picture");
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a pixel of the picture")]
        let first = (at.y as usize * self.width as usize + at.x as usize) * 4;
        [self.pixels[first], self.pixels[first + 1], self.pixels[first + 2]]
    }

    /// The colour at the place `(x, y)` of the box, in shares of it.
    pub(super) fn at(&self, (x, y): (f64, f64)) -> [u8; 3] {
        let at = self.to_paper * Point::new(x, y);
        self.on_paper((at.x, at.y))
    }

    /// The colours along a line of the box: `place` gives its places for 0 to 1.
    pub(super) fn along(&self, place: impl Fn(f64) -> (f64, f64)) -> Vec<[u8; 3]> {
        (1..200).map(|n| self.at(place(f64::from(n) / 200.0))).collect()
    }
}

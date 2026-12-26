//! The units of a WMF of a part of a page: how many to the inch, the window, and where a point of the EMF's picture falls in them.

use diacraft_metafile::Seg;
use kurbo::{BezPath, Point, Rect};

/// The most units to the inch: a twip.
const MOST_PER_INCH: f64 = 1440.0;
/// The largest coordinate a record holds, either sign.
pub(super) const EDGE: f64 = 32_767.0;
/// The pixels to the inch of the frame the reader gives the EMF in.
const FRAME_DPI: f64 = 96.0;

/// The units of a WMF of a part of a page.
#[derive(Clone, Copy, Debug)]
pub(super) struct Units {
    /// Units to the inch.
    pub(super) inch: u16,
    /// The width and height of the window, in units.
    pub(super) window: [i16; 2],
    /// Units to a pixel of the EMF's picture.
    pub(super) per_pixel: f64,
}

impl Units {
    /// The units of a part `width` by `height` inches: the most, up to 1,440 to the inch, that keep both sides within 16 bits.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "both are clamped to the range of their type first")]
    pub(super) fn new(width: f64, height: f64) -> Units {
        let side = width.max(height);
        let fit = if side > 0.0 { (EDGE / side).floor() } else { MOST_PER_INCH };
        let inch = fit.clamp(1.0, MOST_PER_INCH);
        let whole = |v: f64| (v * inch).round().clamp(1.0, EDGE) as i16;
        Units { inch: inch as u16, window: [whole(width), whole(height)], per_pixel: inch / FRAME_DPI }
    }

    /// A point of the EMF's picture, in units.
    pub(super) fn point(self, at: [f64; 2]) -> Point {
        Point::new(at[0] * self.per_pixel, at[1] * self.per_pixel)
    }

    /// The part itself: the window, in units.
    pub(super) fn part(self) -> Rect {
        Rect::new(0.0, 0.0, f64::from(self.window[0]), f64::from(self.window[1]))
    }

    /// Whether every coordinate of `r`, and both its sides, fit 16 bits.
    pub(super) fn holds(self, r: Rect) -> bool {
        [r.x0, r.y0, r.x1, r.y1, r.width(), r.height()].iter().all(|v| v.abs() <= EDGE)
    }

    /// `r` in whole units, `[left, top, right, bottom]`, held within 16 bits.
    #[expect(clippy::cast_possible_truncation, reason = "each coordinate is clamped to the range of an i16 first")]
    pub(super) fn box_of(self, r: Rect) -> [i16; 4] {
        [r.x0, r.y0, r.x1, r.y1].map(|v| v.round().clamp(-EDGE, EDGE) as i16)
    }

    /// A path of the EMF's picture, in units.
    pub(super) fn path(self, path: &diacraft_metafile::Path) -> BezPath {
        let at = |q: [f32; 2]| self.point([f64::from(q[0]), f64::from(q[1])]);
        let mut out = BezPath::new();
        for seg in &path.segs {
            // A path that starts with no point has nowhere to go from.
            if out.elements().is_empty() && !matches!(seg, Seg::Move(_)) {
                continue;
            }
            match *seg {
                Seg::Move(q) => out.move_to(at(q)),
                Seg::Line(q) => out.line_to(at(q)),
                Seg::Cubic(a, b, c) => out.curve_to(at(a), at(b), at(c)),
                Seg::Close => out.close_path(),
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/wmf/units/tests.rs"]
mod tests;

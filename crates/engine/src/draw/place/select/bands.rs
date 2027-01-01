//! The edges of a selection's loop, told by their heights: a test of a point or a segment looks only at the edges level with it, so that a loop of hundreds of points over a page of very many
//! shapes costs a few tests for each shape, and not one for each of its edges. An edge is in every band of height it passes through.

use super::{edges, meet, on_segment};
use crate::snap::{P, Rect};

/// The most bands the height of a loop is cut into.
const MAX_BANDS: usize = 128;

/// How far a point may be from an edge and still be on it, in inches: an edge is in the bands this far above and below it too.
const NEAR: f64 = 1.0e-9;

/// The edges of a closed loop by the bands of its height.
pub(super) struct Bands {
    bottom: f64,
    /// Bands to an inch.
    per_inch: f64,
    bands: Vec<Vec<(P, P)>>,
}

impl Bands {
    /// The bands of the loop `poly`, the last point joining the first: as many as it has edges, at most [`MAX_BANDS`].
    pub(super) fn of(poly: &[P]) -> Bands {
        let heights = || poly.iter().map(|p| p.1);
        let bottom = heights().fold(f64::INFINITY, f64::min);
        let height = heights().fold(f64::NEG_INFINITY, f64::max) - bottom;
        let wanted = poly.len().clamp(1, MAX_BANDS);
        // A loop of no height, or of numbers that are none, is one band.
        let count = if height > 0.0 && height.is_finite() { wanted } else { 1 };
        let per_inch = if count > 1 { f64::from(u32::try_from(count).unwrap_or(1)) / height } else { 0.0 };
        let mut found = Bands { bottom, per_inch, bands: vec![Vec::new(); count] };
        for (a, b) in edges(poly) {
            let (from, to) = (found.band_of(a.1.min(b.1) - NEAR), found.band_of(a.1.max(b.1) + NEAR));
            for band in found.bands.iter_mut().take(to + 1).skip(from) {
                band.push((a, b));
            }
        }
        found
    }

    /// The band the height `y` is in: the first for one below the loop, the last for one above it.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a float cast to a whole number saturates, and the result is held to the bands"
    )]
    fn band_of(&self, y: f64) -> usize {
        (((y - self.bottom) * self.per_inch) as usize).min(self.bands.len().saturating_sub(1))
    }

    /// The edges level with the height `y`, each once.
    fn level_with(&self, y: f64) -> &[(P, P)] {
        self.bands.get(self.band_of(y)).map_or(&[], Vec::as_slice)
    }

    /// The edges level with a part of the heights from `low` to `high`: one may be given once for each band it is in.
    fn between(&self, low: f64, high: f64) -> impl Iterator<Item = (P, P)> + '_ {
        let (from, to) = (self.band_of(low - NEAR), self.band_of(high + NEAR));
        self.bands.iter().take(to + 1).skip(from).flatten().copied()
    }

    /// How many tests of an edge [`Bands::contains`] makes of a point at the height `y`.
    pub(super) fn tests_at(&self, y: f64) -> usize {
        self.level_with(y).len()
    }

    /// How many tests of an edge [`Bands::crosses`] makes of the segment from `a` to `b`, at the most.
    pub(super) fn tests_of(&self, a: P, b: P) -> usize {
        let (from, to) = (self.band_of(a.1.min(b.1) - NEAR), self.band_of(a.1.max(b.1) + NEAR));
        self.bands.iter().take(to + 1).skip(from).map(Vec::len).sum()
    }

    /// Whether `p` is inside the loop or on its edge (even-odd rule, the loop closing itself).
    pub(super) fn contains(&self, p: P) -> bool {
        let mut odd = false;
        for &(a, b) in self.level_with(p.1) {
            if on_segment(a, b, p) {
                return true;
            }
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
                odd = !odd;
            }
        }
        odd
    }

    /// Whether the segment from `a` to `b` shares a point with an edge of the loop.
    pub(super) fn crosses(&self, a: P, b: P) -> bool {
        let reach = Rect::of(a, b);
        self.between(reach.y0, reach.y1).any(|(c, d)| meet(a, b, c, d))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/place/select/bands/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/place/select/bands/kani_proofs.rs"]
mod kani_proofs;

//! How far the letters of a face reach over and under the baseline, at a size.

use diacraft_fonts::Face;

/// The shares of the size a face stands over and under the baseline by where it says none: a line box of the size with the baseline three quarters down it.
const DEFAULT_SHARES: (f64, f64) = (0.75, 0.25);

/// How far the letters of a face, or the tallest of several, reach over and under the baseline, in inches.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FaceExtent {
    pub ascent: f64,
    pub descent: f64,
}

impl FaceExtent {
    /// The ascent and the descent `face` states, without the gap it asks for between two lines, at `size`.
    pub fn of(face: &Face, size: f64) -> FaceExtent {
        let stated = (face.ascent_share().max(0.0), face.descent_share().max(0.0));
        let known = stated.0.is_finite() && stated.1.is_finite() && stated.0 + stated.1 > 0.0;
        let (ascent, descent) = if known { stated } else { DEFAULT_SHARES };
        let size = size.max(0.0);
        FaceExtent { ascent: ascent * size, descent: descent * size }
    }

    /// The extent that holds both: the larger ascent and the larger descent, which two faces may give one each.
    pub fn over(self, other: FaceExtent) -> FaceExtent {
        FaceExtent { ascent: self.ascent.max(other.ascent), descent: self.descent.max(other.descent) }
    }
}

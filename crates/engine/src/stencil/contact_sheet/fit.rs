//! Where a drawing's ink is, and the view that puts it, centred, into a picture. The pictures of the templates are fitted the same way.

use diacraft_render::View;
use kurbo::Affine;

/// The most pixels along the longer side of a first frame, which finds where the ink is.
const PROBE_SIDE: f64 = 2400.0;
/// The most pixels to the inch of that frame.
const PROBE_PPI: f64 = 48.0;

/// The box of a frame's ink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    /// `(left, bottom, right, top)`, in paper inches.
    pub paper: (f64, f64, f64, f64),
    /// Whether the ink reaches an edge of the frame, so that some of it may be past it.
    pub at_edge: bool,
}

/// A count of pixels from a real number: the cast saturates, and what is negative or no number reads as 0.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a cast of a real saturates, and a negative or a NaN reads as 0")]
pub(in crate::stencil) fn pixels(real: f64) -> u32 {
    real as u32
}

/// The pixels to the inch of the first frame of a part `width` by `height` paper inches.
pub fn probe_ppi(width: f64, height: f64) -> f64 {
    (PROBE_SIDE / width.max(height)).min(PROBE_PPI)
}

/// The box of what `rgba` (premultiplied, rows of `width` pixels) draws on, where `ppi` pixels are an inch and the upper left corner of the frame is at
/// the paper point `corner`. `None` for a frame that draws nothing.
pub fn ink_in(rgba: &[u8], width: u32, ppi: f64, corner: (f64, f64)) -> Option<Ink> {
    let width = width as usize;
    let height = rgba.len().checked_div(width.checked_mul(4)?)?;
    let (mut left, mut top, mut right, mut bottom) = (usize::MAX, usize::MAX, 0, 0);
    for (i, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] > 8 {
            let (x, y) = (i % width, i / width);
            (left, right, top, bottom) = (left.min(x), right.max(x), top.min(y), bottom.max(y));
        }
    }
    if left > right || top > bottom {
        return None;
    }
    #[expect(clippy::cast_precision_loss, reason = "a pixel's place in a picture, far below what a real holds exactly")]
    let inches = |px: usize| px as f64 / ppi;
    let paper = (corner.0 + inches(left), corner.1 - inches(bottom + 1), corner.0 + inches(right + 1), corner.1 - inches(top));
    Some(Ink { paper, at_edge: left == 0 || top == 0 || right + 1 >= width || bottom + 1 >= height })
}

/// The view that fits `ink` (paper inches), centred, into a picture of `size` pixels with `margin` pixels around it, at no more than `most` pixels to
/// the inch.
pub fn fitted_view(ink: (f64, f64, f64, f64), size: (u32, u32), margin: u32, most: f64) -> View {
    let (bw, bh) = ((ink.2 - ink.0).max(1.0e-3), (ink.3 - ink.1).max(1.0e-3));
    let room = |side: u32| f64::from(side.saturating_sub(margin.saturating_mul(2)).max(1));
    let scale = (room(size.0) / bw).min(room(size.1) / bh).min(most);
    let (cx, cy) = ((ink.0 + ink.2) / 2.0, (ink.1 + ink.3) / 2.0);
    let (half_w, half_h) = (f64::from(size.0) / 2.0, f64::from(size.1) / 2.0);
    View { to_px: Affine::new([scale, 0.0, 0.0, -scale, half_w - cx * scale, half_h + cy * scale]), width: size.0, height: size.1 }
}

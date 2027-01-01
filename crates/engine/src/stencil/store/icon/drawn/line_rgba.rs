//! The pixels of the icon of a line pattern: the line of its picture across the middle of 32 by 32.

use super::super::LinePicture;

/// Where the line starts and how long it is, in pixels: a margin of one is left at each side.
const LEFT: f64 = 1.0;
const WIDE: f64 = 30.0;

/// The least width of a mark, so that a dot is seen.
const DOT: f64 = 2.0;

/// The rows of pixels that the line covers, from the top.
const ROWS: [usize; 2] = [15, 16];

/// The pixels of the icon of `picture`, straight alpha, the rows from the top: black where the line has a mark, as strong as the mark covers of the pixel's column.
pub(super) fn line_rgba(picture: &LinePicture) -> Vec<u8> {
    let mut cover = [0.0_f64; 32];
    for &(from, to) in picture.marks() {
        let (middle, half) = (LEFT + (from + to) / 2.0 * WIDE, ((to - from) * WIDE).max(DOT) / 2.0);
        for (column, covered) in (0_u32..).map(f64::from).zip(&mut cover) {
            *covered += ((middle + half).min(column + 1.0) - (middle - half).max(column)).max(0.0);
        }
    }
    let mut rgba = vec![0_u8; 32 * 32 * 4];
    for (row, pixels) in rgba.as_chunks_mut::<128>().0.iter_mut().enumerate() {
        if ROWS.contains(&row) {
            for (pixel, covered) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(cover) {
                pixel[3] = alpha(covered);
            }
        }
    }
    rgba
}

/// The alpha of a pixel whose column a mark covers by `covered`.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a number from 0 to 255")]
fn alpha(covered: f64) -> u8 {
    (covered.clamp(0.0, 1.0) * 255.0).round() as u8
}

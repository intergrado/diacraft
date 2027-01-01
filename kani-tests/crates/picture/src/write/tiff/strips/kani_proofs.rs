//! The rows of a strip, for every picture a TIFF is written of.

use super::{STRIP_BYTES, rows_per_strip};
use crate::MAX_SIDE;

/// Any row of a picture and any height: a strip has a row at least and no more than the picture, and one of several rows is at most as long as a strip aims at.
#[kani::proof]
fn a_strip_has_a_row_and_no_more_than_fit() {
    // The widest row is 16,384 pixels of three bytes, which 16 bits hold, and the narrowest is one byte.
    let row_bytes = usize::from(kani::any_where(|bytes: &u16| *bytes > 0));
    let height: u32 = kani::any_where(|height: &u32| *height <= MAX_SIDE);
    let rows = rows_per_strip(row_bytes, height);
    assert!(rows >= 1 && rows <= height.max(1));
    assert!(rows == 1 || rows as usize * row_bytes <= STRIP_BYTES);
    // One more row would not fit, or there is none.
    assert!(rows >= height || (rows as usize + 1) * row_bytes > STRIP_BYTES);
    kani::cover!((rows > 1) & (rows < height), "several strips of several rows");
    kani::cover!((rows == 1) & (row_bytes > STRIP_BYTES), "a row longer than a strip aims at");
    kani::cover!((rows == height) & (height > 1), "the whole picture in one");
}

//! The run-length forms of a bitmap's rows, of 8 and of 4 bits a pixel, unpacked to one byte a pixel.

use crate::svm::bounds;

/// Rows being filled, in the order the bitmap stores them.
struct Rows {
    out: Vec<u8>,
    width: usize,
    stride: usize,
    x: usize,
    y: usize,
}

impl Rows {
    /// Sets the next `count` pixels of the row, each to what `value` says of its number. **One past the row's end or the last row is left out and takes no work**: a stream may ask for 255 of them with two bytes.
    fn put(&mut self, count: u8, value: impl Fn(u8) -> u8) {
        let row = self.y.checked_mul(self.stride).and_then(|at| self.out.get_mut(at..)?.get_mut(..self.width));
        let left = row.and_then(|row| row.get_mut(self.x..)).unwrap_or_default();
        for (i, pixel) in (0..count).zip(left) {
            crate::work::pixel_of_a_run();
            *pixel = value(i);
        }
        self.x = self.x.saturating_add(count.into());
    }
}

/// The indices of `data`, `width` by `height`, in rows of whole words: `four` for the form of 4 bits. A stream that ends early
/// leaves the rest at index 0.
pub(super) fn unpack(data: &[u8], width: u32, height: u32, four: bool) -> Option<Vec<u8>> {
    let stride = bounds::row_bytes(width, 8)?;
    let size = bounds::rows_bytes(width, height, 8)?;
    let mut rows = Rows { out: vec![0; size], width: usize::try_from(width).ok()?, stride, x: 0, y: 0 };
    let mut data = data.iter().copied();
    while let (Some(count), Some(value)) = (data.next(), data.next()) {
        match (count, value) {
            (0, 0) => (rows.x, rows.y) = (0, rows.y.saturating_add(1)),
            (0, 1) => break,
            (0, 2) => {
                let (right, down) = (data.next()?, data.next()?);
                (rows.x, rows.y) = (rows.x.saturating_add(right.into()), rows.y.saturating_add(down.into()));
            }
            (0, literal) => literals(&mut rows, &mut data, literal, four),
            (count, value) => rows.put(count, |i| index_of(value, i, four)),
        }
    }
    Some(rows.out)
}

/// `count` pixels that stand as they are, padded to a whole number of 16-bit words.
fn literals(rows: &mut Rows, data: &mut impl Iterator<Item = u8>, count: u8, four: bool) {
    let bytes = if four { count.div_ceil(2) } else { count };
    let mut byte = 0;
    for i in 0..count {
        if !four || i % 2 == 0 {
            byte = data.next().unwrap_or(0);
        }
        rows.put(1, |_| index_of(byte, i, four));
    }
    if bytes % 2 == 1 {
        data.next();
    }
}

/// The index of pixel `i` of a byte: the whole of it, or its halves by turns, the upper first.
fn index_of(byte: u8, i: u8, four: bool) -> u8 {
    match (four, i % 2) {
        (false, _) => byte,
        (true, 0) => byte >> 4,
        (true, _) => byte & 0x0F,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/metafile/src/svm/bitmap/rle/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/metafile/src/svm/bitmap/rle/kani_proofs.rs"]
mod kani_proofs;

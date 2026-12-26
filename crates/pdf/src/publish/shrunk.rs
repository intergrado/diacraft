//! A picture made smaller: each pixel of the result is the mean of the pixels it covers, each by how much of it is covered.

use diacraft_render::Pixmap;

/// How finely a pixel's share is counted.
const WHOLE: u64 = 256;

/// The pixels along one side that one pixel of the result covers: the first of them, and the share of each.
type Span = (usize, Vec<u32>);

/// `image` at `width` by `height` pixels, each at most its own and at least 1. The pixels are premultiplied, so what cannot be seen adds nothing to the colour.
pub(super) fn shrunk(image: &Pixmap, width: u16, height: u16) -> Pixmap {
    let (width, height) = (width.clamp(1, image.width().max(1)), height.clamp(1, image.height().max(1)));
    let (across, down) = (spans(image.width(), width), spans(image.height(), height));
    let row_length = usize::from(image.width());
    let (pixels, _) = image.data_as_u8_slice().as_chunks::<4>();
    // Row by row across, then the rows that a row of the result covers down.
    let narrow: Vec<Vec<[u8; 4]>> = pixels
        .chunks_exact(row_length.max(1))
        .map(|row| across.iter().map(|(first, shares)| mean(row.iter().skip(*first).copied(), shares)).collect())
        .collect();
    let mut made = Pixmap::new(width, height);
    let (rows, _) = made.data_as_u8_slice_mut().as_chunks_mut::<4>();
    for (row, (first, shares)) in rows.chunks_exact_mut(usize::from(width).max(1)).zip(&down) {
        for (x, pixel) in row.iter_mut().enumerate() {
            let column = narrow.iter().skip(*first).map(|row| row.get(x).copied().unwrap_or_default());
            *pixel = mean(column, shares);
        }
    }
    made
}

/// What each of `to` pixels covers of `from`, along one side.
fn spans(from: u16, to: u16) -> Vec<Span> {
    let (from, to) = (u64::from(from), u64::from(to.max(1)));
    (0..to)
        .map(|n| {
            // The ends of the pixel, in shares of a source pixel times `to`: whole numbers.
            let (start, end) = (n * from * WHOLE, (n + 1) * from * WHOLE);
            let unit = to * WHOLE;
            let (first, last) = (start / unit, end.div_ceil(unit).min(from));
            let shares = (first..last.max(first + 1)).map(|at| {
                let covered = end.min((at + 1) * unit).saturating_sub(start.max(at * unit));
                u32::try_from(covered / to).unwrap_or(u32::MAX)
            });
            (usize::try_from(first).unwrap_or(usize::MAX), shares.collect())
        })
        .collect()
}

/// The mean of `pixels`, each counted by its share.
fn mean(pixels: impl Iterator<Item = [u8; 4]>, shares: &[u32]) -> [u8; 4] {
    let (mut sums, mut whole) = ([0u64; 4], 0u64);
    for (pixel, share) in pixels.zip(shares) {
        let share = u64::from(*share);
        whole += share;
        for (sum, value) in sums.iter_mut().zip(pixel) {
            *sum += share * u64::from(value);
        }
    }
    sums.map(|sum| (sum + whole / 2).checked_div(whole).and_then(|value| u8::try_from(value).ok()).unwrap_or_default())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/publish/shrunk/tests.rs"]
mod tests;

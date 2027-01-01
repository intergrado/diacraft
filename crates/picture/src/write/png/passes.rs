//! The passes of a PNG: the whole picture, or the seven of interlacing, each a picture of its own that is read from the
//! picture's rows.

/// Where each pass starts and how far apart its pixels are: from the left, from the top, across, down.
const PASSES: [(usize, usize, usize, usize); 7] = [(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)];

/// The one pass of a picture that is not interlaced.
const WHOLE: [(usize, usize, usize, usize); 1] = [(0, 0, 1, 1)];

/// The pixels one pass takes.
pub(super) struct Pass {
    /// The first column.
    left: usize,
    /// The first row.
    pub(super) top: usize,
    /// The columns from one pixel to the next.
    across: usize,
    /// The rows from one line to the next.
    pub(super) down: usize,
    /// The pixels of each line.
    pub(super) width: usize,
}

impl Pass {
    /// Makes `line` this pass's pixels of a picture's `row`, which holds `stored` bytes to a pixel: the first `channels` of each.
    pub(super) fn line(&self, row: &[u8], stored: usize, channels: usize, line: &mut Vec<u8>) {
        line.clear();
        let taken = row.chunks_exact(stored.max(1)).skip(self.left).step_by(self.across.max(1));
        line.extend(taken.flat_map(|pixel| pixel.iter().take(channels)));
    }
}

/// The passes, in order, of a picture of `width` by `height` pixels. A pass that holds no pixel is left out, as the format says.
pub(super) fn passes(width: usize, height: usize, interlace: bool) -> impl Iterator<Item = Pass> {
    let places: &[_] = if interlace { &PASSES } else { &WHOLE };
    places.iter().filter_map(move |&(left, top, across, down)| {
        let pass = Pass { left, top, across, down, width: width.saturating_sub(left).div_ceil(across) };
        (pass.width > 0 && height > top).then_some(pass)
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/picture/src/write/png/passes/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/picture/src/write/png/passes/kani_proofs.rs"]
mod kani_proofs;

//! The order of the rows of an interlaced GIF.

/// Puts the rows of `indices`, `width` to a row, into the order an interlaced frame holds them: every 8th row from 0, every 8th
/// from 4, every 4th from 2, then every 2nd from 1. The rows move where they are, one of them set aside at a time.
pub(super) fn interlace(indices: &mut [u8], width: u16) {
    let width = usize::from(width).max(1);
    let height = indices.len() / width;
    // The row that goes to each place.
    let passes = [(0, 8), (4, 8), (2, 4), (1, 2)];
    let order: Vec<usize> = passes.into_iter().flat_map(|(first, step)| (first..height).step_by(step)).collect();
    let mut placed = vec![false; height];
    let mut aside = Vec::with_capacity(width);
    for start in 0..height {
        if placed.get(start).copied().unwrap_or(true) {
            continue;
        }
        aside.clear();
        aside.extend_from_slice(indices.get(start * width..(start + 1) * width).unwrap_or_default());
        // Each place of the cycle takes its row from the next, the last one the row set aside.
        let mut at = start;
        loop {
            if let Some(done) = placed.get_mut(at) {
                *done = true;
            }
            let Some(&from) = order.get(at).filter(|&&from| from != start && from < height) else { break };
            indices.copy_within(from * width..(from + 1) * width, at * width);
            at = from;
        }
        if let Some(row) = indices.get_mut(at * width..(at + 1) * width).filter(|row| row.len() == aside.len()) {
            row.copy_from_slice(&aside);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/picture/src/write/gif/rows/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/picture/src/write/gif/rows/kani_proofs.rs"]
mod kani_proofs;

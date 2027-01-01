//! The sums a reader does on the lengths and counts a file claims.

/// Whether `left` bytes can hold `count` things of `each` bytes.
pub(super) fn holds(count: usize, each: usize, left: usize) -> bool {
    count.checked_mul(each).is_some_and(|need| need <= left)
}

/// The bytes of one row of a bitmap, `width` pixels of `bits` each: whole words of 32 bits.
pub(super) fn row_bytes(width: u32, bits: u16) -> Option<usize> {
    let bits = u64::from(width).checked_mul(u64::from(bits))?;
    usize::try_from(bits.checked_add(31)? / 32 * 4).ok()
}

/// The bytes of the rows of a bitmap.
pub(super) fn rows_bytes(width: u32, height: u32, bits: u16) -> Option<usize> {
    row_bytes(width, bits)?.checked_mul(usize::try_from(height).ok()?)
}

/// The most bytes the run-length form of the rows takes: two for each pixel, two at each row's end and two at the end of all.
pub(super) fn run_length_bytes(width: u32, height: u32) -> Option<usize> {
    let row = u64::from(width).checked_mul(2)?.checked_add(2)?;
    usize::try_from(row.checked_mul(u64::from(height))?.checked_add(2)?).ok()
}

/// The entries of the colour table of a bitmap of `bits` a pixel whose header says it uses `used` (0 for all there can be).
pub(super) fn table_entries(bits: u16, used: u32) -> usize {
    if bits > 8 {
        return usize::try_from(used).unwrap_or(usize::MAX);
    }
    let all = 1u32 << bits;
    usize::try_from(if used == 0 { all } else { used.min(all) }).unwrap_or(usize::MAX)
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/metafile/src/svm/bounds/kani_proofs.rs"]
mod kani_proofs;

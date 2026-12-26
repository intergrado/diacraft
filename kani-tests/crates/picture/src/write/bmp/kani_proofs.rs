//! The lengths in the headers of a BMP and the length of its rows, for every size.

use super::{HEADERS, lengths, stride};
use crate::MAX_SIDE;

/// Any table and any pixels: the three lengths are the sums themselves, and a file that 32 bits cannot count is refused.
#[kani::proof]
fn the_lengths_of_a_file_are_exact_or_the_file_is_refused() {
    let (table, data): (usize, usize) = (kani::any(), kani::any());
    let whole = HEADERS as u128 + table as u128 + data as u128;
    match lengths(table, data) {
        Ok(found) => {
            assert!(u128::from(found.file) == whole);
            assert!(u128::from(found.pixels_at) == HEADERS as u128 + table as u128);
            assert!(u128::from(found.data) == data as u128);
        }
        Err(_) => {
            assert!(whole > u128::from(u32::MAX));
        }
    }
    kani::cover!(whole == u128::from(u32::MAX), "the longest file");
    kani::cover!(whole == u128::from(u32::MAX) + 1, "a file one byte too long");
    kani::cover!(whole > usize::MAX as u128, "a sum past what a length holds");
}

/// Any width a picture may have, in each of the depths that the writer has: a row is a multiple of 4 bytes, holds every bit of its pixels and less than 4 bytes more, and all the rows of a picture
/// together are counted by 32 bits.
#[kani::proof]
fn a_row_is_the_least_multiple_of_four_bytes_that_holds_its_pixels() {
    let (width, height): (u32, u32) = (kani::any(), kani::any());
    // The sides that `Pixels::check_size` lets through.
    kani::assume(width >= 1 && width <= MAX_SIDE && height >= 1 && height <= MAX_SIDE);
    let bits = match kani::any::<u8>() % 5 {
        0 => 1_u16,
        1 => 4,
        2 => 8,
        3 => 16,
        _ => 24,
    };
    let row = stride(width, bits);
    let wanted = u64::from(width) * u64::from(bits);
    assert!(row % 4 == 0);
    assert!(row as u64 * 8 >= wanted && row as u64 * 8 < wanted + 32);
    assert!(row as u64 * u64::from(height) < u64::from(u32::MAX) - 2_048);
    kani::cover!((bits == 24) & (width == MAX_SIDE), "the widest row");
    kani::cover!((bits == 1) & (width == 33), "one pixel past a whole row");
}

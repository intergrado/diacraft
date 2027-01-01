//! Kani proofs of the sums that a reader of StarView metafiles does on what a file claims, each for every number of its type.

use super::*;
use crate::limits::{MAX_BITMAP_PIXELS, MAX_BITMAP_SIDE};

/// The sides of a bitmap that is read: no side and no product of the two is past its cap (`bitmap::read`).
fn any_sides() -> (u32, u32) {
    let (width, height): (u32, u32) = kani::any();
    // Its reason: a bitmap past the caps is refused before a sum is made of its sides.
    kani::assume((width >= 1) & (height >= 1) & (width <= MAX_BITMAP_SIDE) & (height <= MAX_BITMAP_SIDE));
    kani::assume(u64::from(width) * u64::from(height) <= MAX_BITMAP_PIXELS);
    (width, height)
}

/// [`holds`] for **every** count and rest, and each size of a thing that a file counts: true just where the things fit into what is left.
#[kani::proof]
fn a_count_holds_just_where_its_things_fit_into_the_bytes_left() {
    let (count, left): (usize, usize) = kani::any();
    for each in [1, 2, 4, 8] {
        assert!(holds(count, each, left) == (count as u128 * each as u128 <= left as u128));
        kani::cover!(holds(count, each, left) & (count > 1), "things that fit");
    }
    kani::cover!(!holds(count, 8, left) & (count.wrapping_mul(8) <= left), "a product that goes round to a small number");
}

/// [`row_bytes`] for **every** width and number of bits: the fewest whole words of 32 bits that hold the pixels.
#[kani::proof]
#[kani::solver(kissat)]
fn a_row_is_the_fewest_whole_words_that_hold_its_pixels() {
    let (width, bits): (u32, u16) = kani::any();
    let pixels = u64::from(width) * u64::from(bits);
    let bytes = row_bytes(width, bits).map(|bytes| bytes as u64);
    assert!(bytes.is_some());
    if let Some(bytes) = bytes {
        assert!((bytes % 4 == 0) & (bytes * 8 >= pixels) & (bytes * 8 < pixels + 32));
        kani::cover!(bytes * 8 == pixels, "a row with nothing over");
        kani::cover!(bytes * 8 == pixels + 31, "a row of one bit and a word");
    }
}

/// [`rows_bytes`] for **every** bitmap that is read, of each number of bits: the rows take four bytes a pixel at the most, whatever the file claims.
#[kani::proof]
#[kani::solver(kissat)]
fn the_rows_of_a_bitmap_take_four_bytes_a_pixel_at_the_most() {
    let (width, height) = any_sides();
    let bits = [1, 4, 8, 16, 24, 32][kani::any_where(|at: &usize| *at < 6)];
    let bytes = rows_bytes(width, height, bits);
    assert!(bytes.is_some_and(|bytes| bytes as u64 <= u64::from(width) * u64::from(height) * 4));
    kani::cover!((bits == 1) & (width == 33), "a row of two words");
    kani::cover!((bits == 32) & (u64::from(width) * u64::from(height) == MAX_BITMAP_PIXELS), "the largest bitmap");
}

/// [`run_length_bytes`] for **every** width and height: twice the pixels, two for each row's end and two for the last, or nothing where no number of 64 bits is that.
#[kani::proof]
#[kani::solver(kissat)]
fn the_most_bytes_of_run_lengths_are_two_a_pixel_and_two_a_row() {
    let (width, height): (u32, u32) = kani::any();
    let most = run_length_bytes(width, height);
    let sum = (u128::from(width) * 2 + 2) * u128::from(height) + 2;
    assert!(most.map(|most| most as u128) == u64::try_from(sum).ok().map(u128::from));
    kani::cover!(most.is_none(), "rows that no 64 bits count");
    kani::cover!(most == Some(2), "no row");
}

/// [`table_entries`] for **every** number of bits and entries: a table of up to 8 bits a pixel has no more entries than there are numbers of so many bits, and none that says 0 is without them.
#[kani::proof]
fn a_color_table_has_no_more_entries_than_a_pixel_can_name() {
    let (bits, used): (u16, u32) = kani::any();
    let entries = table_entries(bits, used);
    if bits <= 8 {
        assert!((1..=1 << bits).contains(&entries));
        assert!((used == 0) | (entries <= used as usize));
        assert!((used == 0) | (used >> bits > 0) | (entries == used as usize));
        kani::cover!((used == 0) & (entries == 256), "all colors of eight bits");
        kani::cover!(entries == used as usize, "the entries that the header says");
    } else {
        assert!(entries == used as usize);
    }
}

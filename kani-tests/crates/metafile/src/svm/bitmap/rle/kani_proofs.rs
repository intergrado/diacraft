//! Kani proofs of the run-length forms of a bitmap: where a pixel is set, and what a short stream of any bytes makes. Streams with runs of every length are compared with a simple model in the tests beside.

use super::*;

/// The bytes of the rows under proof: two rows of one word.
const SIZE: usize = 8;

/// [`Rows::put`] for **every** place, however far the jumps of a stream moved it, and every count: the pixels are set that the row has from there on, each to the value of its number, no other byte changes, and the reader
/// moves on by the whole count.
#[kani::proof]
#[kani::unwind(5)] // A row has four pixels at the most.
fn a_run_sets_the_pixels_that_are_left_in_its_row_and_no_other() {
    let before: [u8; SIZE] = kani::any();
    let (x, y, count, first): (usize, usize, u8, u8) = kani::any();
    let width = kani::any_where(|width: &usize| *width <= 4);
    let mut rows = Rows { out: before.to_vec(), width, stride: 4, x, y };
    rows.put(count, |i| first.wrapping_add(i));
    assert!((rows.out.len() == SIZE) & (rows.y == y) & (rows.x == x.saturating_add(usize::from(count))));
    // Any one byte stands for all of them.
    let (row, column) = (kani::any_where(|at: &usize| *at < 2), kani::any_where(|at: &usize| *at < 4));
    let number = column.wrapping_sub(x);
    let is_set = (row == y) & (column < width) & (column >= x) & (number < usize::from(count));
    let at = row * 4 + column;
    assert!(rows.out[at] == if is_set { first.wrapping_add(number as u8) } else { before[at] });
    kani::cover!(is_set & (row == 1) & (column == 3) & (x == 0), "the last pixel of the last row, in a run from its first");
    kani::cover!((x < width) & (width < 4) & (y == 0) & (count == 255), "a run that goes past its row");
    kani::cover!((x == 4) & (y == 0) & (count > 0), "a run past its row, where the next one begins");
    kani::cover!((x == usize::MAX) & (y == usize::MAX) & (count > 0), "the farthest place");
}

/// [`index_of`] for **every** byte and place: the byte, or its halves by turns.
#[kani::proof]
fn an_index_is_the_byte_or_a_half_of_it() {
    let (byte, at): (u8, u8) = kani::any();
    assert!(index_of(byte, at, false) == byte);
    let half = index_of(byte, at, true);
    assert!(half < 16);
    assert!(half == if at % 2 == 0 { byte / 16 } else { byte % 16 });
    kani::cover!((at % 2 == 1) & (half == 15), "a lower half");
}

/// [`unpack`] for **every** stream of up to five bytes, a run and a literal of up to three pixels, over rows of two pixels: the rows have the size of the bitmap, nothing stands in their filling, and only a jump that is cut
/// off gives none.
#[kani::proof]
#[kani::unwind(4)] // Up to three codes in five bytes, each of up to three pixels.
fn a_short_stream_fills_the_rows_and_no_more() {
    let bytes: [u8; 5] = kani::any();
    let data = &bytes[..kani::any_where(|len: &usize| *len <= 5)];
    // Its reason: a longer run sets more pixels, each as `Rows::put` is proved for any place.
    kani::assume((bytes[0] <= 3) & (bytes[1] <= 3) & (bytes[2] <= 3) & (bytes[3] <= 3) & (bytes[4] <= 3));
    let four = kani::any();
    if let Some(rows) = unpack(data, 2, 2, four) {
        assert!((rows.len() == SIZE) && (rows[2] == 0) && (rows[3] == 0) && (rows[6] == 0) && (rows[7] == 0));
        kani::cover!(!four & (rows[0] == 3) & (rows[1] == 3), "a run over the first row");
        kani::cover!(!four & (rows[4] == 3), "a pixel of the second row");
    } else {
        let is_a_jump = |at: usize| (data.len() > at + 1) && (data[at] == 0) && (data[at + 1] == 2);
        assert!(is_a_jump(0) || is_a_jump(2));
        kani::cover!(true, "a jump that is cut off");
    }
}

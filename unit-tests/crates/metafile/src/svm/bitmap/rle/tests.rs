//! The run-length forms of rows: runs, literals, line ends, jumps and streams that end early.

mod model;

use super::unpack;

#[test]
fn runs_line_ends_and_literals_of_8_bits_fill_rows_of_whole_words() {
    // Three pixels of 5, the line's end, then three literal pixels and their padding byte, then the end.
    let data = [3, 5, 0, 0, 0, 3, 1, 2, 3, 0, 0, 1];
    assert_eq!(unpack(&data, 3, 2, false).unwrap(), [5, 5, 5, 0, 1, 2, 3, 0]);
}

#[test]
fn runs_and_literals_of_4_bits_take_the_upper_half_first() {
    // Five pixels alternating 1 and 2, the line's end, then five literal pixels in three bytes and one byte of padding.
    let data = [5, 0x12, 0, 0, 0, 5, 0x34, 0x56, 0x70, 0, 0, 1];
    assert_eq!(unpack(&data, 5, 2, true).unwrap(), [1, 2, 1, 2, 1, 0, 0, 0, 3, 4, 5, 6, 7, 0, 0, 0]);
}

#[test]
fn a_jump_moves_on_and_what_goes_past_the_rows_is_left_out() {
    let data = [0, 2, 1, 1, 9, 7, 200, 8, 0, 0, 200, 6, 0, 1];
    assert_eq!(unpack(&data, 4, 2, false).unwrap(), [0, 0, 0, 0, 0, 7, 7, 7]);
}

#[test]
fn a_stream_that_ends_early_leaves_the_rest_at_the_first_colour() {
    assert_eq!(unpack(&[2, 1, 0], 4, 1, false).unwrap(), [1, 1, 0, 0]);
    assert_eq!(unpack(&[0, 2, 1], 4, 1, false), None);
}

//! The codes of one row and of the rows of a picture.

use super::{encode, encode_row};

/// The codes of one row.
fn codes(row: &[u8], depth: u8) -> Vec<u8> {
    let mut out = Vec::new();
    encode_row(row, depth, &mut out);
    out
}

#[test]
fn a_run_past_255_pixels_takes_two() {
    assert_eq!(codes(&[7; 300], 8), [255, 7, 45, 7]);
    assert_eq!(codes(&[7; 300], 4), [255, 0x77, 45, 0x77]);
    assert_eq!(codes(&[7; 256], 8), [255, 7, 1, 7]);
}

#[test]
fn different_pixels_are_literals_padded_to_a_whole_word() {
    assert_eq!(codes(&[1, 2, 3], 8), [0, 3, 1, 2, 3, 0]);
    assert_eq!(codes(&[1, 2, 3, 4], 8), [0, 4, 1, 2, 3, 4]);
    assert_eq!(codes(&[1, 2, 3, 4, 5], 4), [0, 5, 0x12, 0x34, 0x50, 0]);
    assert_eq!(codes(&[1, 2, 3, 4, 5, 6, 7], 4), [0, 7, 0x12, 0x34, 0x56, 0x70]);
}

#[test]
fn one_or_two_pixels_are_runs_of_one() {
    assert_eq!(codes(&[1, 2], 8), [1, 1, 1, 2]);
    assert_eq!(codes(&[3], 4), [1, 0x33]);
}

#[test]
fn a_literal_stops_before_two_equal_pixels() {
    assert_eq!(codes(&[1, 2, 3, 4, 4], 8), [0, 3, 1, 2, 3, 0, 2, 4]);
}

#[test]
fn the_rows_run_from_the_bottom_up_and_the_picture_ends_after_the_last() {
    // Two rows of two pixels: the second row of the picture is the first of the file.
    let mut out = Vec::new();
    encode(&[1, 1, 2, 2], 2, 8, &mut out).unwrap();
    assert_eq!(out, [2, 2, 0, 0, 2, 1, 0, 0, 0, 1]);
}

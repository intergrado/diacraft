//! The four passes of an interlaced GIF.

use super::interlace;

/// `rows` of `width` pixels, put in order where they are.
fn interlaced(rows: &[u8], width: u16) -> Vec<u8> {
    let mut rows = rows.to_vec();
    interlace(&mut rows, width);
    rows
}

#[test]
fn rows_stand_in_four_passes() {
    // One pixel a row, its index the number of the row.
    let rows: Vec<u8> = (0..9).collect();
    assert_eq!(interlaced(&rows, 1), [0, 8, 4, 2, 6, 1, 3, 5, 7]);
}

#[test]
fn a_row_stays_whole() {
    assert_eq!(interlaced(&[0, 0, 1, 1, 2, 2, 3, 3, 4, 4], 2), [0, 0, 4, 4, 2, 2, 1, 1, 3, 3]);
}

#[test]
fn one_row_and_two_rows_keep_their_order() {
    assert_eq!(interlaced(&[7, 8, 9], 3), [7, 8, 9]);
    assert_eq!(interlaced(&[1, 2, 3, 4], 2), [1, 2, 3, 4]);
}

/// Every height up to 40, a row of two pixels with its number: every 8th row from 0 comes first, then every 8th from 4, every 4th from 2 and every 2nd from 1, and each row stands once.
#[test]
fn every_height_has_each_row_once_in_its_pass() {
    for height in 0..=40_u8 {
        let rows: Vec<u8> = (0..height).flat_map(|row| [row, row]).collect();
        let pass = |row: &u8| match row % 8 {
            0 => 0,
            4 => 1,
            2 | 6 => 2,
            _ => 3,
        };
        let mut expected: Vec<u8> = (0..height).collect();
        expected.sort_by_key(|row| (pass(row), *row));
        let expected: Vec<u8> = expected.into_iter().flat_map(|row| [row, row]).collect();
        assert_eq!(interlaced(&rows, 2), expected, "{height} rows");
    }
}

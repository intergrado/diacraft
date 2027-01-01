//! Widths and heights over whole hundredths of a millimetre.

mod laid;
mod resized;
mod rows;

use super::{CellWidth, column_stated, columns, frame_that_fits, lay, row_stated};

fn cell(column: usize, columns: usize, least: i64) -> CellWidth {
    CellWidth { column, columns, least }
}

#[test]
fn a_column_without_a_width_takes_its_share_of_what_the_frame_leaves() {
    assert_eq!(column_stated(&[Some(2000), None, None], &[None, Some(1), Some(3)], Some(10_000)), [2000, 2000, 6000]);
    assert_eq!(column_stated(&[None, None], &[None, None], Some(1000)), [500, 500]);
    assert_eq!(column_stated(&[Some(2000), None], &[None, None], None), [2000, 0]);
}

#[test]
fn a_row_without_a_height_takes_an_equal_share_and_else_one_line() {
    assert_eq!(row_stated(&[Some(500), None, None], &[9, 9, 9], Some(2000)), [500, 750, 750]);
    assert_eq!(row_stated(&[Some(2000), None], &[9, 700], Some(1000)), [2000, 700]);
    assert_eq!(row_stated(&[None], &[700], None), [700]);
}

#[test]
fn tracks_are_stretched_to_the_frame_by_their_sizes() {
    assert_eq!(lay(&[500, 1000], &[], Some(3000)), [1000, 2000]);
}

#[test]
fn the_last_track_takes_what_cutting_leaves() {
    assert_eq!(lay(&[100, 100, 100], &[], Some(200)), [67, 67, 66]);
}

#[test]
fn a_table_that_meets_a_least_size_shrinks_more_than_it_needs() {
    assert_eq!(lay(&[2000, 2000], &[1800, 0], Some(3000)), [1800, 200]);
}

#[test]
fn without_a_frame_size_tracks_keep_their_sizes() {
    assert_eq!(lay(&[500, 1000], &[700, 0], None), [700, 1000]);
}

#[test]
fn a_column_in_which_no_cell_begins_is_joined_to_the_one_before() {
    // The second column lies wholly under the first cell's span.
    let shown = columns(&[1000, 3000, 1000], &[cell(0, 2, 100), cell(2, 1, 100)], Some(10_000));
    assert_eq!(shown, [2000, 6000, 2000]);
}

#[test]
fn a_cell_over_the_first_columns_asks_the_last_of_them_for_all() {
    let shown = columns(&[100, 100], &[cell(0, 1, 100), cell(1, 1, 100), cell(0, 2, 1000)], None);
    assert_eq!(shown, [100, 1000]);
}

#[test]
fn a_cell_over_later_columns_asks_the_last_for_what_the_others_lack() {
    let cells = [cell(0, 1, 100), cell(1, 1, 100), cell(2, 1, 100), cell(1, 2, 1000)];
    assert_eq!(columns(&[100, 100, 100], &cells, None), [100, 100, 900]);
}

#[test]
fn the_width_that_fits_leaves_no_column_below_its_least_width() {
    // A fixed row of numbers, so that each run makes the same tables.
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut below = |most: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        i64::try_from(seed % most).expect("a small number")
    };
    for _ in 0..4000 {
        let count = usize::try_from(below(12) + 1).expect("a count");
        let stated: Vec<i64> = (0..count).map(|_| below(8000) + 1).collect();
        let cells: Vec<CellWidth> = (0..count).map(|column| cell(column, 1, below(900) + 100)).collect();
        let taken: i64 = stated.iter().zip(&cells).map(|(stated, cell)| (*stated).max(cell.least)).sum();
        let asked = below(u64::try_from(taken).expect("a size") + 2000);
        let wide = frame_that_fits(&stated, &cells, asked);
        assert!(wide >= asked && wide <= asked.max(taken), "{stated:?} asked for {asked}: {wide}");
        let laid = columns(&stated, &cells, Some(wide));
        assert!(laid.iter().zip(&cells).all(|(laid, cell)| *laid >= cell.least), "{stated:?} at {wide}: {laid:?}");
        let apart = (laid.iter().sum::<i64>() - wide).abs();
        assert!(apart <= i64::try_from(count).expect("a count"), "{stated:?} at {wide}: {laid:?}");
    }
}

/// A width below nothing, which only a made-up drawing can ask for, ends the search too.
#[test]
fn a_width_below_nothing_is_answered() {
    assert_eq!(frame_that_fits(&[10, 10], &[cell(0, 1, 0), cell(1, 1, 0)], -1), 0);
}

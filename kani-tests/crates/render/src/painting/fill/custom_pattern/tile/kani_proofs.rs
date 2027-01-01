//! Kani harnesses of the counts of the copies that cover a fill ([`reaching`], [`counted`]). The places of the copies themselves are pushed into a list, a symbolic number of them, which Kani
//! cannot hold: unit tests go over them.

use super::*;

/// The columns of a tile `$step` wide over any region of the grid, sixteenths to 8 units from the origin and 16 units wide, for a drawing of any place and width of the grid: the first ends past where the region begins and the one before it does not,
/// and the last begins before the region ends and the one after it does not. So the columns are all whose drawing reaches into the region, and no other.
macro_rules! the_columns_cover_the_region {
    ($harness:ident, $step:expr) => {
        #[kani::proof]
        fn $harness() {
            let (from, wide, at, long): (i8, u8, i8, u8) = (kani::any(), kani::any(), kani::any(), kani::any());
            kani::assume(wide > 0);
            let lo = f64::from(from) / 16.0;
            let hi = lo + f64::from(wide) / 16.0;
            let near = f64::from(at) / 16.0;
            let far = near + f64::from(long) / 16.0;
            let cols = reaching((lo, hi), (near, far), $step);
            assert!(cols.end >= cols.start);
            assert!(((cols.start - 1.0) * $step + far <= lo) & (cols.start * $step + far > lo));
            assert!(((cols.end - 1.0) * $step + near < hi) & (cols.end * $step + near >= hi));
            kani::cover!(cols.start < 0.0, "a copy before the origin");
            kani::cover!(cols.end - cols.start == 1.0, "one copy");
            kani::cover!(cols.end == cols.start, "a region between two copies");
        }
    };
}

/// `$columns` columns and any number of rows from 1 on, each copy of `$rows_each` rows of geometry: counted as they are while they are no more than the copies and the rows a shape draws, and
/// refused as too many past either.
macro_rules! copies_are_counted_up_to_the_most {
    ($harness:ident, $columns:expr, $rows_each:expr) => {
        #[kani::proof]
        fn $harness() {
            let (first, row, rows): (i32, i32, u32) = (kani::any(), kani::any(), kani::any());
            kani::assume((first.unsigned_abs() < 1_000_000_000) & (row.unsigned_abs() < 1_000_000_000) & (rows > 0));
            let (cols, rws) = (f64::from(first)..f64::from(first) + $columns, f64::from(row)..f64::from(row) + f64::from(rows));
            let copies = $columns as u64 * u64::from(rows);
            let fits = (copies <= MAX_PATTERN_COPIES as u64) & (copies * $rows_each <= MAX_PATTERN_PIECES as u64);
            match counted(&cols, &rws, $rows_each) {
                Ok(((i, nx), (j, ny))) => {
                    assert!(fits & (i == i64::from(first)) & (j == i64::from(row)));
                    assert!((nx == $columns as i64) & (ny == i64::from(rows)));
                }
                Err(why) => {
                    assert!(!fits & matches!(why, Why::TooMany));
                }
            }
            kani::cover!(fits, "copies that are drawn");
            kani::cover!(!fits, "too many");
        }
    };
}

the_columns_cover_the_region!(the_columns_of_a_tile_of_half_a_unit_cover_the_region, 0.5);
the_columns_cover_the_region!(the_columns_of_a_tile_of_three_quarters_cover_the_region, 0.75);
the_columns_cover_the_region!(the_columns_of_a_tile_of_three_units_cover_the_region, 3.0);
copies_are_counted_up_to_the_most!(one_column_of_copies_is_counted_up_to_the_most, 1.0, 1);
copies_are_counted_up_to_the_most!(a_hundred_columns_of_copies_are_counted_up_to_the_most, 100.0, 4);
copies_are_counted_up_to_the_most!(copies_of_many_rows_are_counted_up_to_the_most_rows, 7.0, 1000);

/// [`counted`] with no column, or with fewer than none, and **any** rows within 10^150: no copy and no row, or refused.
#[kani::proof]
fn with_no_column_there_is_no_row() {
    let (first, fewer, from, to): (i8, bool, f64, f64) = (kani::any(), kani::any(), kani::any(), kani::any());
    kani::assume((from.abs() <= 1.0e150) & (to.abs() <= 1.0e150));
    let first = f64::from(first);
    let none = first..if fewer { first - 1.0 } else { first };
    let (across, up) = (counted(&none, &(from..to), 1), counted(&(from..to), &none, 1));
    assert!(across.is_err() | matches!(across, Ok(((0, 0), (0, 0)))));
    assert!(up.is_err() | matches!(up, Ok(((0, 0), (0, 0)))));
    kani::cover!(across.is_ok() & (to - from > 1.0e18), "more rows than a program goes over");
}

/// [`counted`] of **any** ends of columns and rows within 10^150: what it lets through begins within 10^9 of the origin.
#[kani::proof]
fn copies_begin_near_the_origin_or_are_refused() {
    let ends: [f64; 4] = [kani::any(), kani::any(), kani::any(), kani::any()];
    kani::assume((ends[0].abs() <= 1.0e150) & (ends[1].abs() <= 1.0e150) & (ends[2].abs() <= 1.0e150) & (ends[3].abs() <= 1.0e150));
    let got = counted(&(ends[0]..ends[1]), &(ends[2]..ends[3]), 1);
    if let Ok(((i, nx), (j, ny))) = got {
        assert!((i.abs() < 1_000_000_000) & (j.abs() < 1_000_000_000) & (nx >= 0) & (ny >= 0));
    }
    kani::cover!(got.is_ok(), "counted");
    kani::cover!(got.is_err(), "refused");
}

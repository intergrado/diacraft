//! The rows of an interlaced GIF: each stands once, where the four passes of the format put it.
//!
//! **Not proved here:** more than eight rows, where the first pass has two. Nine rows took 400 seconds, for the list of the passes grows once more. A unit test holds every height up to 40.

use super::interlace;

/// A harness for each height, because the walk's loops follow from it. Each row holds any pixels.
macro_rules! rows_of {
    ($($name:ident: $height:literal, $width:literal;)*) => {$(
        #[kani::proof]
        #[kani::unwind(10)]
        fn $name() {
            let rows: [u8; $height * $width] = kani::any();
            let mut placed = rows;
            interlace(&mut placed, $width);
            let mut is_filled = [false; $height];
            for row in 0..$height {
                let at = place(row, $height);
                assert!(!is_filled[at]);
                is_filled[at] = true;
                for x in 0..$width {
                    assert!(placed[at * $width + x] == rows[row * $width + x]);
                }
            }
        }
    )*};
}

rows_of! {
    one_row_stands_as_it_is: 1, 2;
    two_rows_stand_once_each: 2, 2;
    three_rows_stand_once_each: 3, 2;
    five_rows_stand_once_each: 5, 2;
    eight_rows_stand_once_each: 8, 1;
}

/// Where the row `row` of `height` stands, by the rule of the format: first every 8th row from 0, then every 8th from 4, every 4th from 2 and every 2nd from 1.
fn place(row: usize, height: usize) -> usize {
    let (first, second, third) = (height.div_ceil(8), height.saturating_sub(4).div_ceil(8), height.saturating_sub(2).div_ceil(4));
    match row % 8 {
        0 => row / 8,
        4 => first + row / 8,
        2 | 6 => first + second + row / 4,
        _ => first + second + third + row / 2,
    }
}

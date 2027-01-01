//! What holds of a table that got a new size: each cell has the height that its words need and each column its least width, and the table is as large as asked, or as small as its cells allow but for hundredths of a millimetre.

use proptest::prelude::*;

use super::super::{CellWidth, RowCell, columns, frame_that_fits, holds, least_widths, portion, row_heights_resized, shared};
use super::rows::{sum, table};

fn cell(row: usize, rows: usize, least: i64) -> RowCell {
    RowCell { row, rows, least }
}

/// Every list of `sizes` sizes up to `most`.
fn every(sizes: usize, most: i64) -> Vec<Vec<i64>> {
    (0..sizes).fold(vec![Vec::new()], |lists, _| lists.iter().flat_map(|list| (0..=most).map(|size| [list.as_slice(), &[size]].concat())).collect())
}

/// The least height that `rows` rows take together when each of `cells` has the height that its words need: the longest way from the top to the bottom.
fn lowest(cells: &[RowCell], rows: usize) -> i64 {
    let mut edges = vec![0; rows + 1];
    for end in 1..=rows {
        let ending = cells.iter().filter(|cell| cell.row + cell.rows == end).map(|cell| edges[cell.row] + cell.least);
        edges[end] = ending.fold(edges[end - 1], i64::max);
    }
    edges[rows]
}

/// Every table of two rows up to 6 hundredths high, with a cell over both, in every frame up to 14: it is as high as the frame, or as low as its words allow, to the hundredth.
#[test]
fn two_rows_with_a_new_size_are_as_high_as_asked_or_as_low_as_their_words_allow() {
    for (needs, need) in every(2, 5).into_iter().flat_map(|needs| (0..=12).map(move |need| (needs.clone(), need))) {
        let cells = [cell(0, 1, needs[0]), cell(1, 1, needs[1]), cell(0, 2, need)];
        let lowest = lowest(&cells, 2);
        for stated in every(2, 6) {
            for frame in 0..=14 {
                let laid = row_heights_resized(&stated, &cells, frame);
                let empty = sum(&stated) == 0 && lowest == 0;
                assert_eq!(sum(&laid), if empty { 0 } else { frame.max(lowest) }, "{stated:?} for {cells:?} in {frame} gives {laid:?}");
                assert!(laid[0] >= needs[0] && laid[1] >= needs[1], "{stated:?} for {cells:?} in {frame} gives {laid:?}");
            }
        }
    }
}

/// Every table of three rows up to 6 hundredths high, with a cell in each, in every frame up to 20: only cutting makes it a hundredth higher than its frame while a row has some height to give.
#[test]
fn three_rows_with_a_new_size_are_a_hundredth_too_high_at_most_while_a_row_has_height_to_give() {
    let mut cut = 0;
    for needs in every(3, 3) {
        let cells = [cell(0, 1, needs[0]), cell(1, 1, needs[1]), cell(2, 1, needs[2])];
        for stated in every(3, 6).into_iter().filter(|stated| sum(stated) > 0) {
            for frame in 0..=20 {
                let laid = row_heights_resized(&stated, &cells, frame);
                let above = sum(&laid) - frame;
                assert!(above >= 0 && (above <= 1 || laid == needs), "{stated:?} for {needs:?} in {frame} gives {laid:?}");
                cut += usize::from(above == 1 && laid != needs);
            }
        }
    }
    assert!(cut > 0, "no table lost a hundredth by cutting");
}

/// Every table of three columns up to 5 hundredths wide, asked for every width from -2 to 18: at the width it gets no column is below its least, and all of the width is given out but for a hundredth that cutting takes.
#[test]
fn three_columns_take_the_width_they_get() {
    let mut wider = 0;
    for needs in every(3, 4) {
        let cells = [0, 1, 2].map(|column| CellWidth { column, columns: 1, least: needs[column] });
        for stated in every(3, 5) {
            let whole = sum(&columns(&stated, &cells, None));
            for wanted in -2..=18i64 {
                let asked = wanted.max(0);
                let frame = frame_that_fits(&stated, &cells, wanted);
                let shown = columns(&stated, &cells, Some(frame));
                assert!((asked..=asked.max(whole)).contains(&frame), "{stated:?} for {needs:?} asked for {asked} gets {frame}");
                assert!(
                    holds(&shown, &needs) && (whole == 0 || (0..=1).contains(&(sum(&shown) - frame))),
                    "{stated:?} for {needs:?} in {frame} gives {shown:?}"
                );
                wider += usize::from(asked < frame && frame < whole);
            }
        }
    }
    assert!(wider > 0, "no table got a width between the one asked for and the sum of its columns");
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 4096,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// Cells over several rows, rows in which no cell begins, and up to 99 rows. A table gets no lower than its frame, and never higher than the greater of the frame and the rows that the file states, raised for their words.
    #[test]
    fn a_new_size_leaves_each_cell_the_height_of_its_words(table in table()) {
        let first = table.laid(None);
        let frame = sum(&first) * table.frame / 1000;
        let laid = row_heights_resized(&table.stated, &table.cells, frame);
        prop_assert_eq!(laid.len(), table.stated.len());
        for cell in &table.cells {
            let room = sum(&laid[cell.row..cell.row + cell.rows]);
            prop_assert!(room >= cell.least, "{:?} has {} in {:?}", cell, room, laid);
        }
        prop_assert!(laid.iter().all(|row| *row >= 0), "{:?}", laid);
        prop_assert!((frame..=frame.max(sum(&first))).contains(&sum(&laid)), "{:?} in a frame of {}", laid, frame);
        if table.cells.iter().all(|cell| cell.rows == 1) {
            let least = |row: usize| table.cells.iter().filter(|cell| cell.row == row).map(|cell| cell.least).max();
            let all_least = laid.iter().enumerate().all(|(row, height)| Some(*height) == least(row));
            let cut = i64::try_from(laid.len()).unwrap() - 2;
            prop_assert!(all_least || sum(&laid) <= frame + cut.max(0), "{:?} in a frame of {}", laid, frame);
        }
    }

    /// A cell over several rows can make the 100 passes run out before the rows have given all they can. Of a table with up to six rows of 4 cm no more than a millimetre is left then.
    #[test]
    fn a_table_is_no_millimetre_higher_than_asked_and_than_its_words_need(
        rows in proptest::collection::vec((1..4000i64, 0..1500i64), 2..7), over in (0..6usize, 2..7usize), need in 0..6000i64, asked in prop_oneof![-50..50i64, 0..20_000i64],
    ) {
        let (stated, needs): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
        let first = over.0.min(stated.len() - 2);
        let mut cells: Vec<_> = needs.iter().enumerate().map(|(row, need)| cell(row, 1, *need)).collect();
        cells.push(cell(first, over.1.min(stated.len() - first), need));
        let lowest = lowest(&cells, stated.len());
        let frame = if asked < 50 { lowest + asked } else { asked }.max(0);
        let laid = row_heights_resized(&stated, &cells, frame);
        let above = sum(&laid) - frame.max(lowest);
        prop_assert!((0..100).contains(&above), "{:?} for {:?} in a frame of {} is {} too high", laid, cells, frame, above);
    }

    /// All shares of the parts of a whole together lose less than one hundredth each by cutting, and a whole shared by itself gives its parts: the proofs of [`shared`](super::super::shared) and of [`Joined`](super::super::Joined) take any such numbers.
    #[test]
    fn cut_shares_lose_less_than_one_each(amount in any::<i64>(), parts in proptest::collection::vec(prop_oneof![0..4000i64, 0..=i64::MAX / 10], 1..10)) {
        let whole = sum(&parts);
        prop_assume!(whole > 0);
        let lost = i128::from(amount) - parts.iter().map(|&part| i128::from(portion(amount, part, whole))).sum::<i128>();
        prop_assert!(lost.unsigned_abs() < parts.len() as u128, "{} lost of {} in {:?}", lost, amount, parts);
        prop_assert!(parts.iter().all(|&part| portion(whole, part, whole) == part), "{:?}", parts);
    }

    /// The width that a table gets for one asked for, with cells over several columns too, where one below nothing counts as nothing: the one asked for when the columns take it, never less, and in it each column has its least width and no more than cutting takes is lost. The width asked for lies
    /// next to the least widths in half of the cases, where one width fits and the next does not.
    #[test]
    fn a_width_for_a_new_size_leaves_each_column_its_least(
        tracks in proptest::collection::vec((prop_oneof![3 => 1..6000i64, 1 => 1..1000i64], 0..800i64), 1..13), over in (0..12usize, 1..4usize), need in 0..3000i64, wanted in -5000..40_000i64, near in any::<bool>(),
    ) {
        let (stated, needs): (Vec<_>, Vec<_>) = tracks.into_iter().unzip();
        let wide = |column: usize, columns: usize, least: i64| CellWidth { column, columns, least };
        let from = over.0 % stated.len();
        let mut cells: Vec<_> = needs.iter().enumerate().map(|(column, need)| wide(column, 1, *need)).collect();
        cells.push(wide(from, over.1.min(stated.len() - from), need));
        let wanted = if near { frame_that_fits(&stated, &cells, 0) + wanted % 60 } else { wanted };
        let asked = wanted.max(0);
        let mut pass = columns(&stated, &cells, None);
        let whole = sum(&pass);
        let least = least_widths(&stated, &mut cells.clone(), true);
        let fits = (whole == asked || shared(&mut pass, &least, asked - whole)) && holds(&pass, &least);
        let frame = frame_that_fits(&stated, &cells, wanted);
        prop_assert!((asked..=asked.max(whole)).contains(&frame), "{} for {} in {:?}", frame, asked, stated);
        prop_assert!(frame == asked || !fits, "{:?} fits in {} and gets {}", pass, asked, frame);
        let shown = columns(&stated, &cells, Some(frame));
        prop_assert!(shown.iter().zip(&needs).all(|(shown, need)| shown >= need), "{:?} for {:?} in {}", shown, cells, frame);
        let cut = i64::try_from(shown.len()).unwrap() - 2;
        prop_assert!((frame..=frame + cut.max(0)).contains(&sum(&shown)), "{:?} for {:?} in {}", shown, cells, frame);
    }
}

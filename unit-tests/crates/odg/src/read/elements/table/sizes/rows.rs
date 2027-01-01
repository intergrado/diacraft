//! What holds of the heights that rows get for the words of their cells, in any table with cells over several rows, rows in which no cell begins, and up to 99 rows.

use proptest::prelude::*;

use super::super::{RowCell, portion, row_heights};

/// The most rows of a table here. Each pass of the loop of R7 but the last takes a row out of the sharing for good, so its 100 passes are enough for one row fewer.
const MOST_ROWS: usize = 99;

#[derive(Clone, Debug)]
pub(super) struct Table {
    pub(super) stated: Vec<i64>,
    pub(super) cells: Vec<RowCell>,
    /// The height of the frame, in thousandths of what the rows take before the frame is looked at.
    pub(super) frame: i64,
}

impl Table {
    /// The rows in a frame of the height that the table has for it, or without a frame.
    pub(super) fn laid(&self, frame: Option<i64>) -> Vec<i64> {
        row_heights(&self.stated, &self.cells, frame)
    }

    /// The last row of the cell in which a cell begins: the cell asks this one and those joined to it for what the rows before lack.
    fn asked_row(&self, cell: &RowCell) -> usize {
        (cell.row..cell.row + cell.rows)
            .rev()
            .find(|&row| self.cells.iter().any(|other| other.row == row))
            .expect("the cell itself begins in its first row")
    }
}

/// A size in hundredths of a millimetre: nothing, one, that of a row on a page, or one past every page.
fn size() -> impl Strategy<Value = i64> {
    prop_oneof![1 => Just(0i64), 1 => Just(1), 4 => 0..4000i64, 1 => 0..3_000_000i64]
}

pub(super) fn table() -> impl Strategy<Value = Table> {
    prop_oneof![9 => 1..7usize, 1 => 60..=MOST_ROWS].prop_flat_map(|rows| {
        let over = prop_oneof![3 => Just(1usize), 2 => Just(2), 1 => Just(3)];
        let column = proptest::collection::vec((over, size()), rows);
        (proptest::collection::vec(size(), rows), proptest::collection::vec(column, 1..4), 200..2000i64).prop_map(move |(stated, columns, frame)| {
            let mut cells = Vec::new();
            for column in columns {
                let mut from = 0;
                for (over, least) in column {
                    let over = over.min(rows - from);
                    if over > 0 {
                        cells.push(RowCell { row: from, rows: over, least });
                    }
                    from += over;
                }
            }
            Table { stated, cells, frame }
        })
    })
}

pub(super) fn sum(sizes: &[i64]) -> i64 {
    sizes.iter().sum()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 4096,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// A cell of one row has the height that its words need. One over several rows lacks no more than the rows before its last shrank by. The same table is laid out as it is again just when no cell lacks anything.
    #[test]
    fn a_cell_lacks_height_only_where_the_rows_it_goes_over_shrank(table in table()) {
        let first = table.laid(None);
        let frame = sum(&first) * table.frame / 1000;
        let laid = table.laid(Some(frame));
        let mut has_room = true;
        for cell in &table.cells {
            let room = sum(&laid[cell.row..cell.row + cell.rows]);
            let before = cell.row..table.asked_row(cell);
            let shrank = sum(&first[before.clone()]) - sum(&laid[before]);
            prop_assert!(cell.least - room <= shrank, "{:?} has {} and its rows shrank by {} in {:?}", cell, room, shrank, laid);
            prop_assert!(cell.rows > 1 || room >= cell.least, "{:?} is lower than its words in {:?}", cell, laid);
            has_room &= room >= cell.least;
        }
        if frame >= sum(&first) {
            prop_assert_eq!(sum(&laid), frame);
        }
        let again = row_heights(&laid, &table.cells, Some(sum(&laid)));
        prop_assert_eq!(again == laid, has_room, "{:?} and then {:?}", laid, again);
    }

    /// Each share of the parts of a whole, and all of them together, lie between nothing and the amount: the proofs of [`lay`](super::super::lay) take any such numbers for them.
    #[test]
    fn shares_are_parts_of_the_amount(amount in any::<i64>(), parts in proptest::collection::vec(prop_oneof![size(), 0..=i64::MAX / 10], 1..10)) {
        let whole = sum(&parts);
        let shares: Vec<i64> = parts.iter().map(|&part| portion(amount, part, whole)).collect();
        for share in shares.iter().copied().chain([sum(&shares)]) {
            prop_assert!(share >= amount.min(0) && share <= amount.max(0), "{} of {} in {:?}", share, amount, shares);
        }
    }
}

/// The least tables of the two things that do not hold: a cell over both rows is one short, and gets its height when the table is laid out again; and a table ends lower than its frame.
#[test]
fn a_merged_cell_can_lack_height_and_a_table_can_end_lower_than_its_frame() {
    let cell = |row, rows, least| RowCell { row, rows, least };
    let merged = [cell(0, 1, 1), cell(1, 1, 1), cell(0, 2, 3)];
    assert_eq!(row_heights(&[2, 0], &merged, Some(2)), [1, 1]);
    assert_eq!(row_heights(&[1, 1], &merged, Some(2)), [1, 2]);
    assert_eq!(row_heights(&[5, 2], &[cell(0, 1, 1), cell(1, 1, 1)], Some(3)), [1, 1]);
}

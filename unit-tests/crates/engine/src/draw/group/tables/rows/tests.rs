use std::collections::{BTreeSet, HashSet};

use diacraft_doc::CellMark;

use super::{Changed, Member, rows_to_do};

/// A cell whose old words were measured, at `row` over `rows_spanned` rows.
fn member(id: u32, row: u32, rows_spanned: u32) -> Member {
    let mark = CellMark { row, column: 0, rows_spanned, columns_spanned: 1, old_height: Some(0.0) };
    Member { at: 0, id, mark, width: 1.0 }
}

#[test]
fn a_cell_over_several_rows_brings_its_last_row_whatever_number_of_rows_the_file_states() {
    // The words of the cell in row 1 changed. It stands in the span of rows 0 to 2, whose last row stands in the span of rows 2 to 4. The span from row 6 holds no changed row.
    let members = [member(1, 6, u32::MAX), member(2, 2, 3), member(3, 0, 3), member(4, 1, 1)];
    let change = Changed { page: 0, table: 0, words: HashSet::from([4]), resized: false };
    assert_eq!(rows_to_do(&change, &members), BTreeSet::from([1, 2, 4]));
}

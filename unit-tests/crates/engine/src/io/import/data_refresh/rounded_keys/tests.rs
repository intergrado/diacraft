use std::sync::Arc;

use diacraft_doc::data_sets::{Cell, Column, ColumnType, DataSet, DataSetParts, Key, Row};

use super::super::{left_out, match_rows};

/// Rows of an identifier and a name, as a data set or a file holds them.
fn cells(rows: &[[&str; 2]]) -> Vec<Vec<Cell>> {
    rows.iter().map(|row| row.iter().map(|text| Some(Box::from(*text))).collect()).collect()
}

/// A data set keyed by its `ID`, a column of type `kind`, whose rows have the ids 1, 2 and on.
fn keyed(kind: ColumnType, rows: &[[&str; 2]]) -> DataSet {
    let rows = (1..).zip(cells(rows)).map(|(id, values)| Row { id, values: values.into_boxed_slice() }).collect();
    DataSet::new(DataSetParts {
        id: 1,
        name: Arc::from("people"),
        columns: vec![Column::new("ID", "_VisDM_ID").of_type(kind), Column::new("Name", "_VisDM_Name")],
        rows,
        key: Key::Columns(vec![Arc::from("ID")]),
        ..DataSetParts::default()
    })
    .unwrap()
}

/// The id each row of the file gets, how many are new, how many the set lost and how many share their key.
fn matched(set: &DataSet, file: &[[&str; 2]]) -> (Vec<u32>, usize, usize, usize) {
    let matched = match_rows(set, cells(file)).unwrap();
    (matched.rows.iter().map(|row| row.id).collect(), matched.added.len(), matched.removed, matched.repeated.len())
}

/// A drawing of an earlier version has 12345678901234568 where the file has 12345678901234567. The row is the same one.
#[test]
fn a_row_whose_identifier_was_rounded_keeps_its_id() {
    let set = keyed(ColumnType::Number, &[["7", "Ann"], ["12345678901234568", "Bo"]]);
    assert_eq!(matched(&set, &[["12345678901234567", "Bo"], ["7", "Ann"]]), (vec![2, 1], 0, 0, 0));
    assert_eq!(matched(&set, &[["12345678901234567.89", "Bo"], ["7", "Ann"]]), (vec![2, 1], 0, 0, 0));
}

/// Two identifiers that were rounded to one are told apart by their order in the file, and are no longer rows of one key.
#[test]
fn rows_that_were_rounded_to_one_identifier_keep_their_ids_in_the_order_of_the_file() {
    let set = keyed(ColumnType::Number, &[["12345678901234568", "Ann"], ["12345678901234568", "Bo"]]);
    assert_eq!(matched(&set, &[["12345678901234567", "Ann"], ["12345678901234568", "Bo"]]), (vec![1, 2], 0, 0, 0));
}

/// Once the set has the digits, an identifier is only itself: its neighbour is another row.
#[test]
fn a_set_that_has_the_digits_matches_them_alone() {
    let exact = keyed(ColumnType::Number, &[["12345678901234567", "Ann"], ["12345678901234568", "Bo"]]);
    assert_eq!(matched(&exact, &[["12345678901234568", "Bo"], ["12345678901234567", "Ann"]]), (vec![2, 1], 0, 0, 0));
    assert_eq!(matched(&exact, &[["12345678901234568", "Bo"], ["12345678901234569", "Cy"]]), (vec![2, 3], 1, 1, 0));
    let text = keyed(ColumnType::String, &[["12345678901234568", "Bo"]]);
    assert_eq!(matched(&text, &[["12345678901234567", "Ann"]]), (vec![2], 1, 1, 0));
}

/// A number that a float holds as it is was never rounded, so another one that rounds to it is another row.
#[test]
fn a_number_that_was_not_rounded_is_not_taken_for_its_neighbour() {
    for [held, neighbour] in [["9007199254740992", "9007199254740993"], ["10000000000000000", "10000000000000001"]] {
        let set = keyed(ColumnType::Number, &[[held, "Ann"]]);
        assert_eq!(matched(&set, &[[neighbour, "Bo"]]), (vec![2], 1, 1, 0), "{held}");
        assert_eq!(matched(&set, &[[neighbour, "Bo"], [held, "Ann"]]), (vec![2, 1], 1, 0, 0), "{held}");
    }
}

/// When the file has more rows of a rounded identifier than the set, only the one with the very digits is known.
#[test]
fn a_rounded_identifier_with_more_rows_in_the_file_matches_its_own_digits() {
    let set = keyed(ColumnType::Number, &[["12345678901234568", "Bo"]]);
    assert_eq!(matched(&set, &[["12345678901234567", "Ann"], ["12345678901234568", "Bo"]]), (vec![2, 1], 1, 0, 0));
}

/// A row left out at the import stays out though the drawing has its identifier rounded.
#[test]
fn a_row_left_out_with_a_rounded_identifier_stays_out() {
    let set = keyed(ColumnType::Number, &[["7", "Ann"]]);
    let entries = [vec![Arc::from("12345678901234568")]];
    assert_eq!(left_out(&set, &entries, &cells(&[["12345678901234567", "Bo"], ["7", "Ann"]])), [true, false]);
}

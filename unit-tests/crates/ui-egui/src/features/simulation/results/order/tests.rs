use diacraft_engine::simulation::Cell;

use super::*;

/// A table of one column.
fn column(cells: &[Cell]) -> Vec<Vec<Cell>> {
    cells.iter().map(|cell| vec![cell.clone()]).collect()
}

#[test]
fn numbers_sort_as_numbers_and_empty_cells_stand_last_both_ways() {
    let rows = column(&[Cell::Time(10.0), Cell::None, Cell::Time(2.0), Cell::Time(9.0), Cell::None]);
    assert_eq!(order(&rows, Some((0, false)), 0), [2, 3, 0, 1, 4]);
    assert_eq!(order(&rows, Some((0, true)), 0), [0, 3, 2, 1, 4]);
    assert_eq!(order(&rows, None, 0), [0, 1, 2, 3, 4]);
}

#[test]
fn equal_rows_keep_their_order_and_pinned_rows_their_place() {
    let rows = column(&[Cell::Count(1), Cell::Count(2), Cell::Count(1), Cell::Count(0)]);
    assert_eq!(order(&rows, Some((0, false)), 1), [0, 2, 1, 3]);
    assert_eq!(order(&rows, Some((0, true)), 1), [1, 0, 2, 3]);
}

#[test]
fn texts_sort_without_regard_to_case_and_an_empty_one_is_nothing() {
    let rows = column(&[Cell::Text("b".to_owned()), Cell::Text("A".to_owned()), Cell::Text("c".to_owned()), Cell::Text(String::new())]);
    assert_eq!(order(&rows, Some((0, false)), 0), [1, 0, 2, 3]);
    assert_eq!(order(&rows, Some((0, true)), 0), [2, 0, 1, 3]);
}

#[test]
fn a_column_that_is_not_there_sorts_nothing() {
    let rows = column(&[Cell::Count(2), Cell::Count(1)]);
    assert_eq!(order(&rows, Some((5, false)), 0), [0, 1]);
    assert_eq!(order(&rows, Some((0, false)), 9), [0, 1], "more pinned rows than rows");
}

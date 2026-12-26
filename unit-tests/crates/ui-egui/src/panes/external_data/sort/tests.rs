use diacraft_engine::doc::data_sets::{ColumnType, DataSets, Key as RowKey, NewDataSet};

use super::*;

/// A data set of one column of `kind` with these values, one a row.
fn one_column(kind: ColumnType, values: &[&str]) -> DataSets {
    let mut sets = DataSets::default();
    let new = NewDataSet {
        name: "T".to_owned(),
        source: None,
        columns: vec![Column::new("V", "_VisDM_V").of_type(kind)],
        rows: values.iter().map(|v| vec![(!v.is_empty()).then(|| Box::from(*v))]).collect(),
        key: RowKey::RowOrder,
        time_refreshed: None,
    };
    sets.add(new).unwrap();
    sets
}

/// The values of the rows as the grid would show them, sorted by the column.
fn arranged(kind: ColumnType, values: &[&str], ascending: bool) -> Vec<String> {
    let sets = one_column(kind, values);
    let set = sets.iter().next().unwrap();
    let sort = Sort { set: set.id(), column: "V".into(), ascending };
    order_of(set, Some(&sort)).into_iter().map(|at| set.rows().get(at).unwrap().values[0].as_deref().unwrap_or_default().to_owned()).collect()
}

#[test]
fn numbers_compare_as_numbers_and_blank_cells_come_last_both_ways() {
    let values = ["12", "", "7", "40", "7.5"];
    assert_eq!(arranged(ColumnType::Number, &values, true), ["7", "7.5", "12", "40", ""]);
    assert_eq!(arranged(ColumnType::Number, &values, false), ["40", "12", "7.5", "7", ""]);
}

#[test]
fn texts_compare_without_regard_to_case_and_equal_rows_keep_their_order() {
    assert_eq!(arranged(ColumnType::String, &["b", "A", "a", "C"], true), ["A", "a", "b", "C"]);
    assert_eq!(arranged(ColumnType::String, &["b", "A", "a", "C"], false), ["C", "b", "a", "A"]);
}

#[test]
fn accented_words_sort_beside_their_plain_ones_both_ways() {
    let values = ["Zoë", "Emile", "Émile", "eve"];
    assert_eq!(arranged(ColumnType::String, &values, true), ["Emile", "Émile", "eve", "Zoë"]);
    assert_eq!(arranged(ColumnType::String, &values, false), ["Zoë", "eve", "Émile", "Emile"]);
}

#[test]
fn booleans_put_false_before_true_and_dates_and_durations_go_by_time() {
    assert_eq!(arranged(ColumnType::Boolean, &["yes", "no", "1", "0"], true), ["no", "0", "yes", "1"]);
    assert_eq!(arranged(ColumnType::Date, &["2026-03-05", "2025-12-31", "2026-03-04"], true), ["2025-12-31", "2026-03-04", "2026-03-05"]);
    assert_eq!(arranged(ColumnType::Duration, &["2 d", "36 hours", "1 week"], true), ["36 hours", "2 d", "1 week"]);
    assert_eq!(arranged(ColumnType::Currency, &["$1,000", "$12", "$200"], true), ["$12", "$200", "$1,000"]);
}

#[test]
fn a_value_that_is_no_value_of_its_type_comes_after_those_that_are() {
    assert_eq!(arranged(ColumnType::Number, &["n/a", "3", "1", "?"], true), ["1", "3", "?", "n/a"]);
    assert_eq!(arranged(ColumnType::Number, &["n/a", "3", "1", "?"], false), ["n/a", "?", "3", "1"]);
}

#[test]
fn no_sort_or_a_sort_by_a_column_that_is_not_there_is_the_data_sets_own_order() {
    let sets = one_column(ColumnType::Number, &["3", "1", "2"]);
    let set = sets.iter().next().unwrap();
    assert_eq!(order_of(set, None), [0, 1, 2]);
    let hostile = Sort { set: set.id(), column: "Nope".into(), ascending: true };
    assert_eq!(order_of(set, Some(&hostile)), [0, 1, 2]);
}

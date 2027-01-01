use diacraft_report::Run;

use super::*;
use crate::bookmarks::Bookmarks;

fn column(share: u16) -> Column {
    Column { share, align: Align::Left }
}

fn cell(words: &str) -> Cell {
    Cell { runs: vec![Run::plain(words)] }
}

fn none() -> Bookmarks {
    Bookmarks::of(&diacraft_report::Report::default(), &diacraft_report::Outline::default())
}

#[test]
fn widths_go_by_the_shares_and_are_equal_when_one_has_none() {
    assert_eq!(widths(&[column(1), column(3)], 400.0), [100.0, 300.0]);
    assert_eq!(widths(&[column(0), column(3)], 400.0), [200.0, 200.0]);
}

#[test]
fn a_row_of_much_text_or_many_lines_may_break_across_pages() {
    assert!(short(&[cell("a few words"), cell("")]));
    assert!(!short(&[cell(&"x".repeat(SHORT_BYTES + 1))]));
    assert!(!short(&[cell("1\n2\n3\n4\n5\n6")]));
}

#[test]
fn a_table_with_no_column_or_no_row_is_none() {
    assert!(tables(&Table::default(), 400.0, &none()).is_empty());
    let empty = Table { columns: vec![column(1)], ..Table::default() };
    assert!(tables(&empty, 400.0, &none()).is_empty());
}

#[test]
fn a_table_longer_than_a_word_table_takes_is_split_and_each_part_has_the_header() {
    let table = Table { columns: vec![column(1)], header: vec![cell("Head")], rows: vec![vec![cell("row")]; MAX_ROWS], row_heads: false };
    let parts = tables(&table, 400.0, &none());
    let rows: Vec<usize> = parts.iter().map(|(part, _)| part.rows.len()).collect();
    assert_eq!(rows, [MAX_ROWS, 2]);
    assert!(parts.iter().all(|(part, whole)| part.rows[0][0].header && !part.rows[1][0].header && whole.len() == part.rows.len()));
}

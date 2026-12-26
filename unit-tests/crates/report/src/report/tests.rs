use super::*;
use crate::anchor::Anchor;
use crate::picture::Picture;
use crate::run::Run;
use crate::table::{Cell, Column, Table};
use crate::text_kind::TextKind;

fn text(kind: TextKind) -> Block {
    Block::Text { kind, runs: vec![Run::plain("x")] }
}

fn heading(level: u8) -> Block {
    text(TextKind::Heading { level, anchor: Some(Anchor::new("r", &[1])), listed: true })
}

fn cell(text: &str) -> Cell {
    Cell { runs: vec![Run::plain(text)] }
}

fn table(columns: usize, header: Vec<Cell>, rows: Vec<Vec<Cell>>) -> Block {
    Block::Table(Table { columns: vec![Column::default(); columns], header, rows, row_heads: false })
}

fn picture(width: f64, height: f64) -> Block {
    Block::Picture(Picture { slot: 0, alt: String::new(), caption: Vec::new(), width, height, wide: false })
}

fn refused(block: Block) -> Result<(), Error> {
    let mut report = Report::default();
    let result = report.push(block);
    assert!(result.is_ok() || report.blocks().is_empty(), "a refused block is not added");
    result
}

#[test]
fn a_heading_level_outside_1_to_9_is_refused() {
    assert_eq!(refused(heading(0)), Err(Error::HeadingLevel));
    assert_eq!(refused(heading(1)), Ok(()));
    assert_eq!(refused(heading(9)), Ok(()));
    assert_eq!(refused(heading(10)), Err(Error::HeadingLevel));
}

#[test]
fn a_list_level_above_8_is_refused() {
    assert_eq!(refused(text(TextKind::ListItem { level: 8, number: Some(1) })), Ok(()));
    assert_eq!(refused(text(TextKind::ListItem { level: 9, number: None })), Err(Error::ListLevel));
    assert_eq!(refused(text(TextKind::ListMore { level: 8 })), Ok(()));
    assert_eq!(refused(text(TextKind::ListMore { level: 9 })), Err(Error::ListLevel));
}

#[test]
fn a_row_with_too_few_cells_is_filled() {
    let mut report = Report::default();
    report.push(table(3, vec![cell("a")], vec![vec![], vec![cell("b"), cell("c"), cell("d")]])).unwrap();
    let Some(Block::Table(table)) = report.blocks().first() else {
        panic!("a table");
    };
    assert_eq!(table.header, [cell("a"), Cell::default(), Cell::default()]);
    assert_eq!(table.rows, [vec![Cell::default(), Cell::default(), Cell::default()], vec![cell("b"), cell("c"), cell("d")]]);
}

#[test]
fn a_table_with_no_header_row_stays_with_none() {
    let mut report = Report::default();
    report.push(table(2, Vec::new(), vec![vec![cell("a")]])).unwrap();
    let Some(Block::Table(table)) = report.blocks().first() else {
        panic!("a table");
    };
    assert!(table.header.is_empty());
}

#[test]
fn a_row_with_too_many_cells_is_refused() {
    assert_eq!(refused(table(1, Vec::new(), vec![vec![cell("a"), cell("b")]])), Err(Error::RowTooLong));
    assert_eq!(refused(table(1, vec![cell("a"), cell("b")], Vec::new())), Err(Error::RowTooLong));
}

#[test]
fn a_table_has_at_most_63_columns() {
    assert_eq!(refused(table(63, Vec::new(), Vec::new())), Ok(()));
    assert_eq!(refused(table(64, Vec::new(), Vec::new())), Err(Error::TooManyColumns));
}

#[test]
fn a_picture_needs_a_finite_size_above_0() {
    assert_eq!(refused(picture(1.5, 0.001)), Ok(()));
    for (width, height) in [(0.0, 1.0), (1.0, 0.0), (-1.0, 1.0), (f64::NAN, 1.0), (1.0, f64::INFINITY), (f64::NEG_INFINITY, 1.0)] {
        assert_eq!(refused(picture(width, height)), Err(Error::PictureSize), "{width} by {height}");
    }
}

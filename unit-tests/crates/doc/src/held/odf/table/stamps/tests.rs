use std::sync::Arc;

use super::*;
use crate::held::odf::CellMark;
use crate::parts::shape::Text;
use crate::sheet::Section;
use crate::{CellName, Value};

fn number(n: f64) -> Cell {
    Cell::constant(Value::number9(n))
}

/// A member with `mark`, standing at `x` by a formula that names the group `group`.
fn member(mark: MemberMark, group: u32, x: f64) -> Shape {
    let mut shape = Shape::new(1);
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("PinX"), Cell::with_formula(&format!("Sheet.{group}!Width*0.5"), Some(Value::number9(x))));
    let mut outline = Section::new("Geometry", Some(0));
    let mut row = Row { ix: Some(1), row_type: Some(Arc::from("RelMoveTo")), ..Row::default() };
    row.cells.insert(CellName::new("X"), number(0.0));
    outline.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(outline));
    shape.ext.make_mut().odf.held.push(mark.held());
    shape
}

fn cell(column: u32, old_height: Option<f64>) -> MemberMark {
    MemberMark::Cell(CellMark { row: 0, column, rows_spanned: 1, columns_spanned: 1, old_height })
}

fn saying(mut shape: Shape, words: &str) -> Shape {
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(words.into())], ..Text::default() }));
    shape
}

#[test]
fn the_looks_stamp_is_over_values_and_not_formulas() {
    let at = |group, x| looks_stamp([&member(cell(0, None), group, x)]);
    assert_eq!(at(1, 2.0), at(9, 2.0), "a copy's formulas name another group");
    assert_eq!(at(1, 2.0), at(1, 2.000_000_000_1), "below a millionth of an inch");
    assert_ne!(at(1, 2.0), at(1, 2.000_01));
    assert_eq!(at(1, 0.0), at(1, -0.0));
}

#[test]
fn the_looks_stamp_sees_a_member_gone_a_mark_moved_and_a_point_moved() {
    let first = member(cell(0, None), 1, 2.0);
    let second = member(cell(1, None), 1, 2.0);
    let both = looks_stamp([&first, &second]);
    assert_ne!(both, looks_stamp([&first]));
    assert_ne!(both, looks_stamp([&second, &first]));
    let mut bent = second.clone();
    let outline = Arc::make_mut(&mut Arc::make_mut(&mut bent.sheet).sections[0]);
    Arc::make_mut(&mut outline.rows[0]).cells.insert(CellName::new("X"), number(0.5));
    assert_ne!(both, looks_stamp([&first, &bent]));
}

#[test]
fn words_change_the_words_stamp_alone() {
    let plain = member(cell(0, None), 1, 2.0);
    let said = saying(plain.clone(), "one");
    assert_eq!(looks_stamp([&plain]), looks_stamp([&said]));
    assert_ne!(words_stamp([&plain]), words_stamp([&said]));
    assert_ne!(words_stamp([&said]), words_stamp([&saying(plain.clone(), "two")]));
    assert_eq!(words_stamp([&said]), words_stamp([&saying(member(cell(0, None), 1, 3.0), "one")]), "a place is no word");
}

#[test]
fn the_words_stamp_leaves_out_changed_cells_and_lines() {
    let kept = saying(member(cell(0, None), 1, 2.0), "one");
    let changed = saying(member(cell(1, Some(0.5)), 1, 2.0), "two");
    let lines = member(MemberMark::Lines, 1, 2.0);
    assert_eq!(words_stamp([&kept]), words_stamp([&kept, &changed, &lines]));
}

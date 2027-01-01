use std::sync::Arc;

use diacraft_calc::{CellError, Value as Calc};
use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, ShapeRef, SheetRef, Value};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_units::Unit;

use super::*;
use crate::draw::worked::{counts, reset_counts};

fn user(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}

fn sheet() -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0))
}

/// A drawing last saved on 2030-04-05 whose shape holds, in a `User` row for each name, the formula given and no saved value.
fn drawing(rows: &[(&str, &str)]) -> Document {
    let shape = rows.iter().fold(ShapeBuilder::new(1), |shape, (row, formula)| shape.set(user(row), Cell::with_formula(formula, None)));
    let saved = Cell::with_formula("1+1", Some(Value::from_text("9")));
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape.set(user("Saved"), saved))).build();
    Arc::make_mut(&mut doc.props).modified = Some(Arc::from("2030-04-05T12:00:00Z"));
    doc
}

fn whole(worked: &Worked<'_>, row: &str) -> Option<Calc> {
    worked.worked_value(&sheet(), &user(row))
}

#[test]
fn a_whole_value_keeps_its_unit_and_its_kind() {
    let doc = drawing(&[("Length", "1 in+1 in"), ("Day", "DOCLASTSAVE()"), ("Words", "\"ab\"&\"c\""), ("Paint", "RGB(1,2,3)"), ("Nothing", "NA()")]);
    let worked = Worked::new(&doc);
    assert!(matches!(whole(&worked, "Length"), Some(Calc::Number(q)) if q.unit != Unit::Unitless && (q.stored - 2.0).abs() < 1e-9));
    assert!(matches!(whole(&worked, "Day"), Some(Calc::Number(q)) if q.unit == Unit::Date), "a date stays a date");
    assert!(matches!(whole(&worked, "Words"), Some(Calc::Text(text)) if &*text == "abc"));
    assert!(matches!(whole(&worked, "Paint"), Some(Calc::Color(c)) if (c.r, c.g, c.b) == (1, 2, 3)));
    assert!(matches!(whole(&worked, "Nothing"), Some(Calc::Error(CellError::Na))), "no value is an answer");
}

#[test]
fn a_function_the_evaluator_lacks_and_a_cell_read_as_saved_give_none() {
    let doc = drawing(&[("Lacked", "NOSUCHFUNCTION(1)")]);
    let worked = Worked::new(&doc);
    assert_eq!(whole(&worked, "Lacked"), None);
    assert_eq!(whole(&worked, "Saved"), None, "a value saved beside the formula is the cell's");
    assert_eq!(whole(&worked, "Missing"), None, "no cell");
}

#[test]
fn a_whole_value_is_worked_out_once() {
    let doc = drawing(&[("Words", "\"a\"")]);
    reset_counts();
    let worked = Worked::new(&doc);
    for _ in 0..3 {
        assert!(whole(&worked, "Words").is_some());
    }
    let counts = counts();
    assert_eq!((counts.worked_out, counts.found, counts.evaluators), (1, 2, 1), "{counts:?}");
}

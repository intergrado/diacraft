use crate::{Cell, FormulaSlot, Value};

#[test]
fn an_automatic_colour_is_a_black_cell_with_a_mark() {
    let cell = Cell::automatic_colour();
    assert_eq!(cell.value.as_ref().map(Value::text), Some("0"));
    assert_eq!(cell.formula, FormulaSlot::Absent);
    assert!(cell.is_automatic_colour());
}

#[test]
fn black_without_the_mark_is_no_automatic_colour() {
    assert!(!Cell::text_constant("0").is_automatic_colour());
    assert!(!Cell::text_constant("#000000").is_automatic_colour());
    assert_ne!(Cell::text_constant("0"), Cell::automatic_colour());
}

#[test]
fn a_cell_that_holds_another_colour_or_a_formula_is_no_automatic_colour_whatever_its_mark_says() {
    let red = Cell { value: Some(Value::from_text("#ff0000")), ..Cell::automatic_colour() };
    let formula = Cell { raw: Cell::automatic_colour().raw, ..Cell::with_formula("0", Some(Value::from_text("0"))) };
    assert!(!red.is_automatic_colour());
    assert!(!formula.is_automatic_colour());
}

#[test]
fn a_copy_held_as_inherited_with_its_value_is_automatic_still() {
    let held = Cell { formula: FormulaSlot::Inherit, ..Cell::automatic_colour() };
    assert!(held.is_automatic_colour());
}

#[test]
fn ending_the_mark_leaves_the_other_attributes() {
    let mut cell = Cell::automatic_colour();
    cell.raw.push("Kept", "yes");
    cell.end_automatic_colour();
    assert_eq!(cell.raw.iter().collect::<Vec<_>>(), [("Kept", "yes")]);
    assert_eq!(cell.value.as_ref().map(Value::text), Some("0"));
}

#[test]
fn every_automatic_colour_shares_one_list_of_attributes() {
    let (a, b) = (Cell::automatic_colour(), Cell::automatic_colour());
    let list = |cell: &Cell| cell.raw.shared_list().map(std::sync::Arc::as_ptr);
    assert!(list(&a).is_some());
    assert_eq!(list(&a), list(&b));
}

#[test]
fn what_a_cell_shows_keeps_an_automatic_colour_and_drops_a_formula() {
    let inherited = Cell { formula: FormulaSlot::Inherit, ..Cell::automatic_colour() };
    assert_eq!(inherited.as_shown(), Some(Cell::automatic_colour()));
    let worked_out = Cell::with_formula("RGB(255,0,0)", Some(Value::from_text("#ff0000")));
    assert_eq!(worked_out.as_shown(), Some(Cell::text_constant("#ff0000")));
    assert_eq!(Cell::new().as_shown(), None);
}

#[test]
fn a_write_begins_with_no_error_and_no_mark_and_keeps_the_rest() {
    let mut cell = Cell { error: Some("#REF!".into()), unit: Some("COLOR".into()), ..Cell::automatic_colour() };
    cell.begin_write();
    assert_eq!(cell, Cell { unit: Some("COLOR".into()), ..Cell::text_constant("0") });
}

#[test]
fn the_mark_is_no_attribute_that_a_cell_carries() {
    let mut cell = Cell::automatic_colour();
    assert_eq!((cell.carries_attributes(), cell.sign()), (false, "~"));
    cell.raw.push("Kept", "yes");
    assert!(cell.carries_attributes());
    assert_eq!(Cell::text_constant("0").sign(), "");
}

#[test]
fn a_row_with_an_automatic_colour_has_another_stamp_than_one_with_the_same_black() {
    let row = |cell: Cell| {
        let mut row = crate::Row::default();
        row.cells.insert(crate::CellName::new("Color"), cell);
        row
    };
    let (automatic, black) = (row(Cell::automatic_colour()), row(Cell::text_constant("0")));
    assert_ne!(crate::stamp_text_row(&automatic), crate::stamp_text_row(&black));
    assert_ne!(crate::stamp_text_group(&automatic, crate::TextGroup::Color), crate::stamp_text_group(&black, crate::TextGroup::Color));
}

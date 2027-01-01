use diacraft_doc::{CellAddr, Document, RowKey};

use super::{differ_by_the_mark, one_number, read_decimal, spelling_of_cell, with_points};
use crate::eval::calls::registry::Spelling;

#[test]
fn a_mark_between_digits_becomes_the_point() {
    for (text, want) in [("1,5", "1.5"), ("a, b,5 1,", "a, b,5 1,"), ("5' 3,25\"", "5' 3.25\""), ("1,2,3", "1.2.3"), ("", ""), ("é1,5é", "é1.5é")]
    {
        assert_eq!(with_points(text, ','), want, "{text}");
    }
}

#[test]
fn one_number_is_read_with_either_mark_and_a_call_is_none() {
    let stored = |text: &str, mark| one_number(text, mark).map(|q| q.stored);
    assert_eq!(stored("1,5", Some(',')), Some(1.5));
    assert_eq!(stored("1.5", Some(',')), Some(1.5));
    assert_eq!(stored(" -1,5E-3 ", Some(',')), Some(-0.0015));
    assert_eq!(stored("2,5 in", Some(',')), Some(2.5));
    assert_eq!(stored("1,5", None), None);
    for none in ["1.234,5", "1,2,3", "MAX(1,5)", "1,", ",5", "a1,5", ""] {
        assert_eq!(stored(none, Some(',')), None, "{none}");
    }
}

#[test]
fn a_decimal_is_read_with_the_mark_of_the_drawing_s_language() {
    let mut doc = Document::new_blank();
    assert_eq!((read_decimal(&doc, "1,5"), read_decimal(&doc, "1.5")), (None, Some(1.5)));
    std::sync::Arc::make_mut(&mut doc.props).language = Some("de-DE".into());
    assert_eq!((read_decimal(&doc, "1,5"), read_decimal(&doc, "1.5"), read_decimal(&doc, "1.234,5")), (Some(1.5), Some(1.5), None));
}

#[test]
fn a_cell_of_a_number_is_worked_out_in_the_universal_spelling() {
    for name in ["Width", "Angle", "LineColor", "LinePattern"] {
        assert_eq!(spelling_of_cell(&CellAddr::direct(name)), Spelling::Universal, "{name}");
    }
    for (section, cell) in [("User", "Value"), ("Property", "Value"), ("Property", "Label"), ("Scratch", "A"), ("Field", "Value"), ("Own", "Value")] {
        assert_eq!(spelling_of_cell(&CellAddr::in_row(section, None, RowKey::name("Row"), cell)), Spelling::Shown, "{section}.{cell}");
    }
}

#[test]
fn two_spellings_differ_by_the_mark_alone() {
    assert!(differ_by_the_mark("Height*1.5", "Height*1,5", ','));
    for (universal, shown) in [("1.5", "1,55"), ("1,5", "1.5"), ("1.5", "1;5")] {
        assert!(!differ_by_the_mark(universal, shown, ','), "{universal} {shown}");
    }
}

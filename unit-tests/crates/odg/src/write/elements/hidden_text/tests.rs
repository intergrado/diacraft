use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Shape, Value};

use super::{HIDE_TEXT, hides_by_its_own_cell, hides_text};
use crate::write::HiddenText;

/// A shape with the `ID` 7 whose `HideText` has this value, or none.
fn shape(hide: Option<&str>) -> Shape {
    let mut shape = Shape::new(7);
    if let Some(value) = hide {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(HIDE_TEXT), Cell::constant(Value::from_text(value)));
    }
    shape
}

#[test]
fn a_cell_of_its_own_hides_the_text_when_it_is_a_number_other_than_0() {
    for (value, hides) in [(None, false), (Some("0"), false), (Some("1"), true), (Some("-1"), true), (Some("no"), false)] {
        assert_eq!(hides_by_its_own_cell(&shape(value)), hides, "{value:?}");
        assert_eq!(hides_text(&shape(value), &HiddenText::default(), Some(1)), hides, "{value:?}, with nothing said by the caller");
    }
}

#[test]
fn the_caller_says_it_for_a_shape_of_one_page() {
    let hidden: HiddenText = Arc::new([(1, 7)].into_iter().collect());
    for (page, hides) in [(Some(1), true), (Some(2), false), (None, false)] {
        assert_eq!(hides_text(&shape(None), &hidden, page), hides, "{page:?}");
    }
    assert!(hides_text(&shape(Some("0")), &hidden, Some(1)), "the caller's answer counts what the shape's cell comes to");
}

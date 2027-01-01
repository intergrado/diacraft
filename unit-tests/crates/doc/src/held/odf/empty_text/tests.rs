use std::sync::Arc;

use super::*;
use crate::sheet::CellAddr;
use crate::{Cell, RowKey, Text, Value};

/// A shape with no text whose paragraph row is aligned as `align` says, holding the record of the rows it has.
fn boxed(align: f64) -> Shape {
    let mut shape = Shape::new(1);
    align_as(&mut shape, align);
    let record = empty_text_record(empty_text_stamp(&shape.sheet));
    shape.ext.make_mut().odf.held.push(record);
    shape
}

fn align_as(shape: &mut Shape, align: f64) {
    let at = CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign");
    Arc::make_mut(&mut shape.sheet).set_cell(&at, Cell::constant(Value::from_number(align).unwrap())).unwrap();
}

#[test]
fn the_record_holds_while_the_rows_are_as_they_were_and_again_once_they_are_back() {
    let mut shape = boxed(1.0);
    assert_eq!(empty_text_as_read(&shape), Some(true));
    align_as(&mut shape, 2.0);
    assert_eq!(empty_text_as_read(&shape), Some(false));
    align_as(&mut shape, 1.0);
    assert_eq!(empty_text_as_read(&shape), Some(true));
    let size = CellAddr::in_row("Character", None, RowKey::Ix(0), "Size");
    Arc::make_mut(&mut shape.sheet).set_cell(&size, Cell::constant(Value::from_number(0.2).unwrap())).unwrap();
    assert_eq!(empty_text_as_read(&shape), Some(false), "a row more is a row the paragraph does not say");
}

#[test]
fn a_shape_with_a_text_or_with_no_record_is_not_asked() {
    let mut shape = boxed(1.0);
    shape.text = Some(Arc::new(Text::default()));
    assert_eq!(empty_text_as_read(&shape), None);
    assert_eq!(empty_text_as_read(&Shape::new(2)), None);
}

/// The other values of the group have an attribute or a node, and the values of the other groups that are a stamp alone are of their group.
#[test]
fn only_a_stamp_alone_of_the_text_group_is_the_record() {
    let record = empty_text_record(empty_text_stamp(&Sheet::default()));
    assert!(is_empty_text_record(&record));
    let padding = Held { attrs: RawAttrs::from_pairs([("fo:padding", "1mm")]), ..record.clone() };
    let geometry = Held { group: HeldGroup::Geometry, ..record.clone() };
    let unstamped = Held { stamp: None, ..record };
    for other in [padding, geometry, unstamped] {
        assert!(!is_empty_text_record(&other), "{other:?}");
    }
}

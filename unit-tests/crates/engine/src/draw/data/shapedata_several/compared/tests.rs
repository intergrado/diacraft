use diacraft_doc::RowKey;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// `count` shapes, each with one row `Owner`, holding `values` of the shape's number (from 1).
fn owners(count: u32, value: impl Fn(u32) -> &'static str) -> (Document, Vec<u32>) {
    let mut page = PageBuilder::new();
    for id in 1..=count {
        page = page.shape(ShapeBuilder::new(id).row_cell("Property", None, RowKey::name("Owner"), "Value", value(id)));
    }
    (DocBuilder::new().page(1, page).build(), (1..=count).collect())
}

#[test]
fn the_shapes_past_the_first_other_value_are_not_looked_at() {
    let (doc, ids) = owners(10_000, |id| if id == 2 { "Bo" } else { "Ann" });
    crate::tally::draw::reset();
    let made = compared(&doc, 1, &ids, false).unwrap();
    assert!(made.differs.contains("Owner"));
    assert_eq!(crate::tally::draw::shapes_compared(), 1, "the second shape says so, and the other 9,998 are not looked at");
}

#[test]
fn every_shape_is_looked_at_once_when_they_agree() {
    let (doc, ids) = owners(10_000, |_| "Ann");
    crate::tally::draw::reset();
    let made = compared(&doc, 1, &ids, false).unwrap();
    assert!(made.differs.is_empty());
    assert_eq!(crate::tally::draw::shapes_compared(), 9_999);
}

#[test]
fn a_value_is_the_same_whatever_way_it_is_written() {
    let same = |kind, a, b| alike(kind, a, b);
    assert!(same(Kind::Number, ("5", None), ("5.0", None)));
    assert!(same(Kind::Number, ("1", Some("IN")), ("1", Some("MM"))), "the value is kept in inches, and the unit only says how it is shown");
    assert!(!same(Kind::Number, ("5", None), ("5", Some("IN"))), "a number with no unit is not a length");
    assert!(!same(Kind::Number, ("5", None), ("6", None)));
    assert!(same(Kind::Duration, ("1", Some("ED")), ("1", Some("EH"))));
    assert!(same(Kind::Boolean, ("1", Some("BOOL")), ("TRUE", None)));
    assert!(!same(Kind::Boolean, ("1", Some("BOOL")), ("0", Some("BOOL"))));
    assert!(same(Kind::String, ("a", Some("STR")), ("a", None)));
    assert!(!same(Kind::String, ("5", None), ("5.0", None)), "a string is its text");
    assert!(same(Kind::Date, ("0", None), ("", None)), "a date never set is no value");
    assert!(!same(Kind::Date, ("0", None), ("2026-03-04T00:00:00", Some("DATE"))));
    assert!(same(Kind::Currency, ("5.0000USD", Some("CY")), ("5USD", Some("CY"))));
    assert!(!same(Kind::Currency, ("5USD", Some("CY")), ("5EUR", Some("CY"))));
}

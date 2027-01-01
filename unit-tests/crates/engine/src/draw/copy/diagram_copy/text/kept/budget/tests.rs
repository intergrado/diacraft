use std::sync::Arc;

use diacraft_doc::{CustomProp, Document, Format, RawAttrs};
use diacraft_mxfile::limits::MAX_KEPT_LABELS_BYTES;

use super::{KeptBudget, READ_BYTES};

#[test]
fn the_bytes_given_back_are_taken_from_the_budget() {
    let budget = KeptBudget::new();
    assert!(budget.fits(MAX_KEPT_LABELS_BYTES));
    budget.give(MAX_KEPT_LABELS_BYTES - 1);
    assert!(budget.fits(1) && !budget.fits(2));
}

#[test]
fn a_reading_is_counted_whether_the_label_is_given_back_or_not() {
    let budget = KeptBudget::new();
    assert!(budget.read(READ_BYTES - 1));
    assert!(!budget.read(2));
    assert!(budget.read(1));
    assert!(!budget.read(1));
    assert!(budget.fits(1), "reading gives nothing back");
}

#[test]
fn a_reading_costs_the_label_the_cells_properties_and_with_placeholders_the_names_of_the_drawings_data() {
    let mut doc = Document::empty();
    let name = Arc::from("k".repeat(100));
    let custom = CustomProp { format: Format::Vsdx, name, value_type: Arc::from("lpwstr"), value: Arc::from("v"), raw: RawAttrs::new() };
    Arc::make_mut(&mut doc.props).custom.push(custom);
    let budget = KeptBudget::new();
    let properties = [("ab".to_owned(), "cde".to_owned())];
    assert_eq!(budget.reading_cost(&doc, 10, &[], false), 10);
    assert_eq!(budget.reading_cost(&doc, 10, &properties, false), 16);
    assert_eq!(budget.reading_cost(&doc, 10, &properties, true), 16 + 101);
}

use diacraft_doc::RowKey;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

fn spec(row: &str, value: &str) -> FieldSpec {
    FieldSpec { row: Some(row.to_owned()), value: Some(value.to_owned()), ..FieldSpec::default() }
}

#[test]
fn what_reads_the_values_is_worked_out_once_for_all_the_shapes() {
    let mut page = PageBuilder::new();
    for id in 1..=200 {
        page = page.shape(ShapeBuilder::new(id).row_cell("Property", None, RowKey::name("Owner"), "Value", "Zed"));
    }
    let mut doc = DocBuilder::new().page(1, page).build();
    let ids: Vec<u32> = (1..=200).collect();
    crate::tally::draw::reset();
    let given = give(&mut doc, 1, &ids, &[spec("Owner", "Ann")]).unwrap();
    assert_eq!((given.taken.len(), given.values), (200, 200));
    assert_eq!(crate::tally::draw::value_workings(), 1, "once for the call, not once for each shape");
}

#[test]
fn a_reason_is_told_once_with_every_shape_that_has_it() {
    let mut given = Given::default();
    for (id, why) in [(1, "a"), (2, "b"), (3, "a")] {
        given.keep(id, why.to_owned());
    }
    assert_eq!(given.kept, [Kept { why: "a".to_owned(), ids: vec![1, 3] }, Kept { why: "b".to_owned(), ids: vec![2] }]);
}

#[test]
fn a_note_is_told_once() {
    let mut given = Given::default();
    given.note(["x".to_owned(), "y".to_owned(), "x".to_owned()]);
    assert_eq!(given.notes, ["x", "y"]);
}

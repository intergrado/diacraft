use diacraft_doc::{CellAddr, CellEdit, Document, Owner, RowKey, SheetRef, Value};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::{named_by, write};
use crate::draw::{require_shape, write_cells};

fn two_shapes() -> Document {
    DocBuilder::new().page(1, PageBuilder::new().shape(ShapeBuilder::new(1))).page(2, PageBuilder::new().shape(ShapeBuilder::new(1))).build()
}

fn read(doc: &Document, page: u32, id: u32) -> Option<(u32, u32)> {
    named_by(doc.shape(&doc.find_shape(Owner::Page(page), id)?)?)
}

#[test]
fn each_of_the_two_names_the_other() {
    let mut doc = two_shapes();
    write(&mut doc, (1, 1), (2, 1)).unwrap();
    assert_eq!((read(&doc, 1, 1), read(&doc, 2, 1)), (Some((2, 1)), Some((1, 1))));
}

#[test]
fn a_row_that_is_not_two_whole_numbers_makes_no_pair() {
    let long = "9".repeat(1 << 20);
    for text in ["", "x", "1", "/1", "1/", "1/1/1", "+1/1", "1/-1", " 1/1", "1.0/1", "4294967296/1", long.as_str()] {
        let mut doc = two_shapes();
        let sheet = SheetRef::Shape(require_shape(&doc, 1, 1).unwrap());
        let value = CellAddr::in_row("User", None, RowKey::name("DiaCraftTwin"), "Value");
        write_cells(&mut doc, vec![(sheet, value, CellEdit::Value(Value::from_text(text)))]).unwrap();
        assert_eq!(read(&doc, 1, 1), None, "{}", &text[..text.len().min(20)]);
    }
    assert_eq!(read(&two_shapes(), 1, 1), None, "no row");
}

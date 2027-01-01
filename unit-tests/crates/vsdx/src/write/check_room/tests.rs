//! What the writer takes from the room of the check for its own copy of the drawing and for a file that is larger than its caller counted.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Page, Shape, Value};
use diacraft_sheetxml::model::grown;

use super::{beside_the_copy, beside_the_file};
use crate::write::{WriteOptions, write_with};

/// A drawing of one page of boxes, one for each of `places`.
fn boxes(places: impl Iterator<Item = u32>) -> Document {
    let mut page = Page::new(1, "Page");
    let a_box = |(id, place): (u32, u32)| {
        let mut shape = Shape::new(id);
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text(&format!("{place}.5"))));
        Arc::new(shape)
    };
    page.shapes = (1..).zip(places).map(a_box).collect();
    let mut doc = Document::new_blank();
    doc.pages = std::iter::once(Arc::new(page)).collect();
    doc
}

fn with_room(room: u64) -> WriteOptions {
    WriteOptions { check_room: Some(room), ..WriteOptions::default() }
}

#[test]
fn a_file_no_larger_than_was_counted_leaves_the_room_and_a_larger_one_takes_what_it_has_more() {
    let options = WriteOptions { counted_file: 1_000, ..with_room(500) };
    let left = |file: usize| beside_the_file(&options, file).ok();
    assert_eq!([left(0), left(1_000), left(1_200), left(1_500), left(1_501)], [Some(500), Some(500), Some(300), Some(0), None]);
    assert!(beside_the_file(&options, 1_501).unwrap_err().is_for_the_check());
    assert_eq!(beside_the_file(&WriteOptions::default(), usize::MAX).unwrap(), u64::MAX, "a caller that gives no room sets no limit");
}

#[test]
fn a_copy_that_the_writer_made_of_the_drawing_is_taken_from_the_room_and_no_copy_takes_nothing() {
    let doc = boxes(0..40);
    let mut made = doc.clone();
    let page = Arc::make_mut(made.pages.get_mut(0).unwrap());
    for at in 0..40 {
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinY"), Cell::constant(Value::from_text("7")));
    }
    let copy = grown(&doc, &made, u64::MAX).bytes;
    assert!(copy > 40 * 100, "{copy} bytes for forty boxes");
    assert_eq!(beside_the_copy(&with_room(copy + 9), &doc, &made).unwrap().check_room, Some(9));
    assert!(beside_the_copy(&with_room(copy - 1), &doc, &made).unwrap_err().is_for_the_check());
    assert_eq!(beside_the_copy(&with_room(3), &doc, &doc).unwrap().check_room, Some(3));
    assert_eq!(beside_the_copy(&WriteOptions::default(), &doc, &made).unwrap().check_room, None);
}

#[test]
fn a_save_whose_file_is_larger_than_the_room_and_the_count_is_not_kept() {
    let doc = boxes(0..400);
    let file = write_with(&doc, None, &with_room(1 << 20)).unwrap().bytes.len() as u64;
    let counted = |bytes: u64, room: u64| write_with(&doc, None, &WriteOptions { counted_file: bytes, ..with_room(room) });
    assert!(counted(0, file - 1).unwrap_err().is_for_the_check());
    assert_eq!(counted(file, 64 << 10).unwrap().bytes.len() as u64, file);
}

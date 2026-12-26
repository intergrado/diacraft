//! A save into the file a save from the model wrote, of a drawing that still holds the frames of an `.odg` beside the ids of the file's relationships: the engine keeps such a drawing when the
//! file it wrote does not read as the drawing does. The engine gives the writer the drawing and the baseline without the entries that the save wrote as embeddings, so these tests do.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Format, RawAttrs, Shape, SharedVec, Value};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, write_with};

use super::support::{compound, from_odg, object_shape, page_file, shown, whole};
use crate::read_ok;

/// `doc` without the parts of the other format that `went` names.
fn without(doc: &Document, went: &[Arc<str>]) -> Document {
    let mut out = doc.clone();
    out.parts =
        SharedVec::from_vec(doc.parts.iter().filter(|p| p.format == Format::Vsdx || !went.iter().any(|name| **name == *p.name)).cloned().collect());
    out
}

fn options() -> WriteOptions {
    WriteOptions { now: Some(1_700_000_000), resave_unedited: true, ..WriteOptions::default() }
}

fn save_into(drawing: &Document, last: &Written) -> Written {
    let baseline = without(&last.document, &last.natively);
    let original = OriginalBytes { bytes: &last.bytes, baseline: Some(&baseline) };
    write_with(drawing, Some(&original), &options()).unwrap()
}

/// `doc` with the first shape of the first page one inch to the right.
fn moved(doc: &Document) -> Document {
    let mut out = doc.clone();
    let mut page = (**out.pages.get(0).unwrap()).clone();
    let mut shape = (**page.shapes.get(0).unwrap()).clone();
    let pin = Value::from_number(5.0).unwrap();
    shape.counted_sheet().set_cell(&CellAddr::direct("PinX"), Cell::constant(pin)).unwrap();
    page.shapes.set(0, Arc::new(shape)).unwrap();
    out.pages.set(0, Arc::new(page)).unwrap();
    out
}

#[test]
fn an_unedited_save_into_the_file_keeps_an_object_that_the_drawing_holds_as_an_odg_frame() {
    let drawing = from_odg(&page_file(&object_shape(8, 4, "rId1")));
    let first = write_with(&drawing, None, &options()).unwrap();
    assert_eq!(shown(&first.bytes), [whole("Page-1", 8)]);
    let given = without(&drawing, &first.natively);
    let second = save_into(&given, &first);
    assert!(second.bytes == first.bytes, "an unedited save wrote other bytes");
}

#[test]
fn a_save_into_the_file_after_a_move_keeps_an_object_that_the_drawing_holds_as_an_odg_frame() {
    let drawing = from_odg(&page_file(&object_shape(8, 4, "rId1")));
    let first = write_with(&drawing, None, &options()).unwrap();
    let edited = moved(&without(&drawing, &first.natively));
    let second = save_into(&edited, &first);
    assert_eq!(shown(&second.bytes), [whole("Page-1", 8)]);
    let third = save_into(&edited, &second);
    assert!(third.bytes == second.bytes, "an unedited save wrote other bytes");
    assert!(third.document.parts.iter().any(|p| *p.bytes == compound()[..]), "the baseline holds the object that the file holds");
}

/// A frame put on the page while the file holds the object of another: that object is still the file's, and is neither written again nor carried beside the drawing.
#[test]
fn a_frame_new_to_the_page_leaves_the_object_of_another_frame_to_the_file() {
    let drawing = from_odg(&page_file(&object_shape(8, 4, "rId1")));
    let first = write_with(&drawing, None, &options()).unwrap();
    let mut edited = without(&drawing, &first.natively);
    let held = Arc::clone(edited.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == 8).unwrap());
    let mut picture = (**held.foreign.as_ref().unwrap()).clone();
    (picture.rel_id, picture.attrs) = (None, RawAttrs::from_pairs([("ForeignType", "Bitmap")]));
    let mut frame = Shape { id: 9, kind: held.kind.clone(), foreign: Some(Arc::new(picture)), ..Shape::default() };
    frame.ext.make_mut().odf.style_name = Some(Arc::from("gr1"));
    let mut page = (**edited.pages.get(0).unwrap()).clone();
    page.shapes.push(Arc::new(frame));
    edited.pages.set(0, Arc::new(page)).unwrap();
    let second = save_into(&edited, &first);
    assert_eq!(shown(&second.bytes), [whole("Page-1", 8)]);
    let of = |bytes: &[u8]| {
        let (doc, _) = read_ok(bytes);
        let shape = Arc::clone(doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == 8).unwrap());
        (shape.ext.get().cloned(), doc.parts.iter().filter(|part| *part.bytes == compound()[..]).count())
    };
    assert_eq!(of(&second.bytes), of(&first.bytes), "the markup beside the frame and the parts with its object");
}

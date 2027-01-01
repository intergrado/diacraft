//! **The deepest nesting a drawing may have is read, and written back, on a small stack.** A group is read by a call that calls itself once for each group it
//! holds, so the stack that a file needs is the depth it may have times what one level holds ([`diacraft_testkit_base::stack`]).

use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeList};
use diacraft_odg::test_support::scopes::{self, Part};
use diacraft_odg::{Form, Limits, OriginalPackage, ShapeIndex, WriteOptions, read, write_with};
use diacraft_testkit_base::stack::on_small_stack;

use crate::support::drawing::Drawing;

/// The deepest nesting the reader takes.
const DEPTH: usize = 190;

/// [`DEPTH`] groups, each inside the one before, each with a style of its own and a glue point of its own, round a rectangle.
fn deepest() -> Vec<u8> {
    let styles: String = (0..DEPTH)
        .map(|k| format!(r##"<style:style style:name="g{k}" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#{:06x}"/></style:style>"##, 0x10_0000 + k))
        .collect();
    let mut page = r#"<draw:rect svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"><text:p>in the middle</text:p></draw:rect>"#.to_owned();
    for k in (0..DEPTH).rev() {
        page = format!(r#"<draw:g draw:style-name="g{k}"><draw:glue-point draw:id="{}" svg:x="1cm" svg:y="1cm"/>{page}</draw:g>"#, k + 4);
    }
    let mut drawing = Drawing::a4().auto(&styles).page(&page);
    drawing.version = "1.4".to_owned();
    drawing.bytes()
}

/// The drawing of [`deepest`] read on a small stack, with its index.
fn read_deepest(bytes: &[u8]) -> (Document, ShapeIndex) {
    let (doc, report) = on_small_stack(|| read(bytes, &Limits::default()).unwrap());
    assert_eq!(levels(&doc), DEPTH + 1, "every group, and the rectangle in the last");
    (doc, report.index)
}

/// How deep the first shape of the first page is nested, the shape itself counted.
fn levels(doc: &Document) -> usize {
    let mut list: &ShapeList = &doc.pages.get(0).unwrap().shapes;
    let mut levels = 0;
    while let Some(shape) = list.get(0) {
        levels += 1;
        list = &shape.children;
    }
    levels
}

/// The innermost shape of the first page, to be edited.
fn innermost(doc: &mut Document) -> &mut Shape {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    while !shape.children.is_empty() {
        shape = Arc::make_mut(shape.children.get_mut(0).unwrap());
    }
    shape
}

#[test]
fn the_deepest_groups_are_read_on_a_small_stack_by_every_scope() {
    let bytes = deepest();
    read_deepest(&bytes);
    for part in [Part::Skip, Part::Note, Part::Keep] {
        on_small_stack(|| scopes::read(&bytes, &Limits::default(), |_, _| part).unwrap());
    }
}

#[test]
fn the_deepest_groups_are_written_from_the_model_on_a_small_stack() {
    let (doc, _) = read_deepest(&deepest());
    let written = on_small_stack(|| write_with(&doc, None, &WriteOptions::default()).unwrap());
    read_deepest(&written.bytes);
}

#[test]
fn the_deepest_groups_are_written_back_into_their_file_on_a_small_stack() {
    let bytes = deepest();
    let (mut doc, index) = read_deepest(&bytes);
    let original = OriginalPackage { bytes: &bytes, index: &index };
    let unedited = WriteOptions { content_unchanged: true, ..WriteOptions::default() };
    let same = on_small_stack(|| write_with(&doc, Some(&original), &unedited).unwrap());
    read_deepest(&same.bytes);
    innermost(&mut doc).name = Some(Arc::from("named in the middle"));
    let edited = on_small_stack(|| write_with(&doc, Some(&original), &WriteOptions::default()).unwrap());
    read_deepest(&edited.bytes);
}

#[test]
fn the_deepest_groups_are_saved_as_a_flat_drawing_and_back_on_a_small_stack() {
    let bytes = deepest();
    let (mut doc, index) = read_deepest(&bytes);
    let original = OriginalPackage { bytes: &bytes, index: &index };
    innermost(&mut doc).name = Some(Arc::from("named in the middle"));
    let flat = WriteOptions { form: Some(Form::Flat), ..WriteOptions::default() };
    let made = on_small_stack(|| write_with(&doc, Some(&original), &flat).unwrap());
    let (mut doc, index) = read_deepest(&made.bytes);
    innermost(&mut doc).name = Some(Arc::from("named again"));
    let original = OriginalPackage { bytes: &made.bytes, index: &index };
    let again = on_small_stack(|| write_with(&doc, Some(&original), &WriteOptions::default()).unwrap());
    read_deepest(&again.bytes);
}

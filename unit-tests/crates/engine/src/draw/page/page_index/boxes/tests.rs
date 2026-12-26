use diacraft_doc::Page;

use super::*;
use crate::draw::page_mut;

/// A document whose page 1 has `n` shapes that say nothing.
fn page_of(n: u32) -> Document {
    let mut doc = Document::new_blank();
    let page = page_mut(&mut doc, 1).unwrap();
    for id in 1..=n {
        page.push_shape(Arc::new(Shape::new(id)));
    }
    doc
}

fn page(doc: &Document) -> &Page {
    doc.page(1).unwrap()
}

#[test]
fn a_box_is_kept_for_its_chunk_until_the_chunk_the_units_or_the_masters_change() {
    let mut doc = page_of(130);
    let mut boxes = Boxes::kept();
    assert_eq!(boxes.of(&doc, &page(&doc).shapes, 1.0), vec![None; 3], "nothing is kept yet");
    let read = Span::default();
    boxes.keep(&doc, &page(&doc).shapes, 1.0, &[(0, read), (2, read), (9, read)]);
    assert_eq!(boxes.of(&doc, &page(&doc).shapes, 1.0), vec![Some(read), None, Some(read)], "no chunk stands at the tenth place");
    assert_eq!(boxes.of(&doc, &page(&doc).shapes, 48.0), vec![None; 3], "other units to an inch are another box");
    assert!(boxes.held_bytes() > 0);

    // An edit of a shape of the last chunk replaces that chunk alone.
    let kept = doc.clone();
    page_mut(&mut doc, 1).unwrap().push_shape(Arc::new(Shape::new(131)));
    assert_eq!(boxes.of(&doc, &page(&doc).shapes, 1.0), vec![Some(read), None, None]);
    assert_eq!(
        boxes.of(&kept, &page(&kept).shapes, 1.0),
        vec![Some(read), None, Some(read)],
        "the drawing before the edit has its boxes, as an undo asks for them"
    );

    // Shapes inherit from the masters: with others, no box holds.
    doc.masters.push(Arc::new(Master::default()));
    assert_eq!(boxes.of(&doc, &page(&doc).shapes, 1.0), vec![None; 3]);
}

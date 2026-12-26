use diacraft_doc::Shape;

use super::*;

/// A page that something holds beside its document is freed by the last of its references, whichever that is, and once.
#[test]
fn a_page_held_beside_its_document_is_freed_with_the_last_reference_to_it() {
    let mut page = Page::new(0, "p");
    page.shapes.push(Arc::new(Shape::new(1)));
    let page = Arc::new(page);
    let mut doc = Document::empty();
    doc.pages.push(Arc::clone(&page));
    let mut gone = Released::new();
    assert_eq!(gone.release_page(&page).bytes, 0, "the document holds the page still");
    let with_the_page = gone.release(&doc).bytes;
    let mut gone = Released::new();
    let (of_the_document, of_the_page) = (gone.release(&doc).bytes, gone.release_page(&page).bytes);
    assert!(of_the_document > 0 && of_the_page > 0, "{of_the_document} and {of_the_page}");
    assert_eq!(with_the_page, of_the_document + of_the_page);
}

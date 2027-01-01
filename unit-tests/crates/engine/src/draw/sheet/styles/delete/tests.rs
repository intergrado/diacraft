use std::sync::Arc;

use diacraft_doc::{Document, Shape, SheetRef};

use super::users_of;

#[test]
fn a_walk_past_its_cap_is_refused_and_changes_nothing() {
    let mut doc = Document::new_blank();
    let page = doc.pages.get_mut(0).map(Arc::make_mut).unwrap();
    for id in 1..=3 {
        let mut shape = Shape::new(id);
        Arc::make_mut(&mut shape.sheet).links.fill = Some(9);
        page.shapes.push(Arc::new(shape));
    }
    assert_eq!(users_of(&doc, 9, 3).unwrap().len(), 3);
    let refused = users_of(&doc, 9, 2).unwrap_err();
    assert!(refused.message.contains("too many shapes"), "{}", refused.message);
    assert!(users_of(&doc, 1, 3).unwrap().iter().all(|sheet| !matches!(sheet, SheetRef::Shape(_))));
}

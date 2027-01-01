use std::sync::Arc;

use diacraft_doc::{Document, Shape, Style};

use super::{MAX_SHAPES_WALKED, judge, protection_comparisons, styles_held};
use crate::draw::protect::document_protection::DocumentProtection;

fn with_shapes(count: u32) -> Document {
    let mut doc = Document::new_blank();
    let page = doc.pages.get_mut(0).map(Arc::make_mut).unwrap();
    for id in 1..=count {
        let mut shape = Shape::new(id);
        Arc::make_mut(&mut shape.sheet).links.line = Some(5);
        page.shapes.push(Arc::new(shape));
    }
    doc
}

#[test]
fn a_drawing_with_no_box_on_is_not_compared() {
    let before = Document::new_blank();
    let mut after = before.clone();
    after.title = Arc::from("changed");
    let seen = protection_comparisons();
    judge(&before, &after).unwrap();
    assert_eq!(protection_comparisons(), seen);
    let mut on = before.clone();
    DocumentProtection { styles: true, ..DocumentProtection::default() }.put(&mut on);
    judge(&on, &on.clone()).unwrap();
    assert_eq!(protection_comparisons(), seen + 1);
}

#[test]
fn a_new_style_is_held_by_a_shape_only_as_far_as_the_walk_reaches() {
    let doc = with_shapes(3);
    let style = Arc::new(Style { id: 5, ..Style::default() });
    assert!(styles_held(&doc, &[&style], MAX_SHAPES_WALKED).contains(&5));
    assert!(styles_held(&with_shapes(0), &[&style], MAX_SHAPES_WALKED).is_empty());
    let mut far = with_shapes(2);
    let page = far.pages.get_mut(0).map(Arc::make_mut).unwrap();
    Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(0).unwrap()).sheet).links.line = None;
    Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(1).unwrap()).sheet).links.line = Some(5);
    assert!(!styles_held(&far, &[&style], 1).contains(&5), "the walk stops at its cap");
}

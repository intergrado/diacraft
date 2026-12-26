use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Links, Shape, ShapeType, Sheet, Value};

use super::*;
use crate::theme::{Base, Choice, apply, find, theme_style_id};

/// The one page of a blank drawing.
fn page_id(doc: &Document) -> u32 {
    doc.first_foreground_page().unwrap().id
}

/// A blank drawing whose page has a theme and `count` plain rectangles that hold the root style, with the `ID`s 1 to `count`.
fn themed_page(count: u32) -> Document {
    let mut doc = Document::new_blank();
    let page = page_id(&doc);
    apply(&mut doc, &[page], Choice::Theme(find("tidepool").unwrap(), 0), Base::Root).unwrap();
    let held = crate::draw::page_mut(&mut doc, page).unwrap();
    for id in 1..=count {
        let mut shape = Shape::new(id);
        shape.kind = ShapeType::Shape;
        shape.sheet = Arc::new(Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() });
        held.push_shape(Arc::new(shape));
    }
    doc
}

/// The `ID`s of the shapes of the page that link the `Theme` style for their fill.
fn linked(doc: &Document) -> Vec<u32> {
    let style = theme_style_id(doc).unwrap();
    doc.page(page_id(doc)).unwrap().shapes.iter().filter(|shape| shape.sheet.links.fill == Some(style)).map(|shape| shape.id).collect()
}

#[test]
fn more_shapes_than_one_call_names_all_follow_the_theme() {
    let count = u32::try_from(MAX_FOLLOWED_SHAPES).unwrap() + 50;
    let mut doc = themed_page(count);
    let page = page_id(&doc);
    let ids: Vec<u32> = (1..=count).collect();
    assert!(new_shapes(&mut doc, page, &ids, true).is_err(), "one call names at most {MAX_FOLLOWED_SHAPES}");
    new_shapes_above(&mut doc, page, 0, true).unwrap();
    assert_eq!(linked(&doc), ids);
}

#[test]
fn more_shapes_than_one_call_names_keep_their_own_look_without_a_refusal() {
    let count = u32::try_from(MAX_FOLLOWED_SHAPES).unwrap() + 50;
    let mut doc = themed_page(count);
    let page = page_id(&doc);
    new_shapes_above(&mut doc, page, 0, false).unwrap();
    assert!(linked(&doc).is_empty());
}

#[test]
fn a_shape_at_or_below_the_floor_is_left_and_so_is_one_that_holds_a_colour_scheme() {
    let mut doc = themed_page(4);
    let page = page_id(&doc);
    let held = crate::draw::page_mut(&mut doc, page).unwrap().shapes.get_mut(3).unwrap();
    Arc::make_mut(&mut Arc::make_mut(held).sheet).set_cell(&CellAddr::direct("ColorSchemeIndex"), Cell::constant(Value::from_text("0"))).unwrap();
    new_shapes_above(&mut doc, page, 2, true).unwrap();
    assert_eq!(linked(&doc), [3]);
}

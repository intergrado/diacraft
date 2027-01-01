//! The step of a paste or a duplicate with no place: 3% of the page's longer side.

use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::draw::copy::clipboard::{assert_stepped, corners, ids_of};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run};

#[test]
fn paste_step_on_an_upright_page_is_three_percent_of_its_height() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11.0}));
    let r = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let was = corners(doc(&s), r);
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    let first = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_stepped("an upright page, the first paste", &s, first, was, 0.33 * 25.4);
    let second = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_stepped("an upright page, the second paste", &s, second, was, 0.66 * 25.4);
    let duplicate = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [r]})))[0];
    assert_stepped("an upright page, a duplicate", &s, duplicate, was, 0.33 * 25.4);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn paste_step_on_a_page_across_is_three_percent_of_its_width() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 11.0, "height": 8.5}));
    let r = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let was = corners(doc(&s), r);
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    let first = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_stepped("a page across, the first paste", &s, first, was, 0.33 * 25.4);
    let duplicate = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [r]})))[0];
    assert_stepped("a page across, a duplicate", &s, duplicate, was, 0.33 * 25.4);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn paste_step_on_an_upright_a4_page_is_eight_point_nine_one_millimetres() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"preset": "a4"}));
    run(&mut s, "page.orientation", json!({"orientation": "portrait"}));
    let r = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let was = corners(doc(&s), r);
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_stepped("an upright A4 page", &s, pasted, was, 8.91);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn paste_step_at_one_to_ten_on_an_upright_page_is_three_point_three_inches() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11.0}));
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "in", "drawing": 10.0, "drawing_unit": "in"}));
    let r = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let was = corners(doc(&s), r);
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_stepped("an upright page at 1:10", &s, pasted, was, 3.3 * 25.4);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn paste_step_on_a_page_with_no_height_uses_its_width() {
    let shape =
        ShapeBuilder::new(1).cell("PinX", "3").cell("PinY", "4").cell("Width", "1").cell("Height", "1").cell("LocPinX", "0.5").cell("LocPinY", "0.5");
    let drawing = DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "8.5").shape(shape)).build();
    let mut s = Session::with_test_document(drawing).unwrap();
    let was = corners(doc(&s), 1);
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_stepped("a page with no height", &s, pasted, was, 0.255 * 25.4);
    assert_eq!(check_session(&s), Ok(()));
}

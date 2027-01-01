//! A paste with no place steps from the last paste on the page it lands on, and goes to the old place on any other page.

use diacraft_doc::Document;
use diacraft_engine::draw::shape_frame;
use diacraft_engine::{ClipboardOffer, Session};
use serde_json::{Value as Json, json};

use crate::draw::copy::clip_shapes::fragment_of;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run};

const TOL: f64 = 1.0e-6;

type P = (f64, f64);

fn ids_of(result: &Json) -> Vec<u32> {
    result["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn add_page(s: &mut Session, name: &str) -> u32 {
    id_of(&run(s, "page.add", json!({"name": name})))
}

fn centre(d: &Document, page: u32, id: u32) -> P {
    let f = shape_frame(d, page, id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    (f.x + f.width / 2.0, f.y + f.height / 2.0)
}

fn assert_at(what: &str, d: &Document, page: u32, id: u32, want: P) {
    let got = centre(d, page, id);
    assert!((got.0 - want.0).abs() < TOL && (got.1 - want.1).abs() < TOL, "{what}: shape {id} on page {page} is at {got:?}, want {want:?}");
}

/// A rectangle at (3, 7) on an 8.5 by 11 inch page, whose step is 0.33 in right and down.
fn letter_page_with_rectangle() -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11.0}));
    let r = drop_shape(&mut s, "rectangle", 3.0, 7.0);
    (s, r)
}

#[test]
fn a_paste_steps_by_the_page_it_lands_on() {
    let (mut s, r) = letter_page_with_rectangle();
    let second = add_page(&mut s, "Second");
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    let one = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_at("the first paste on page 1", doc(&s), 1, one, (3.33, 6.67));
    let two = ids_of(&run(&mut s, "edit.paste", json!({"page": second})))[0];
    assert_at("the first paste on page 2", doc(&s), second, two, (3.0, 7.0));
    let two_again = ids_of(&run(&mut s, "edit.paste", json!({"page": second})))[0];
    assert_at("the second paste on page 2", doc(&s), second, two_again, (3.33, 6.67));
    let back = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_at("back on page 1", doc(&s), 1, back, (3.0, 7.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_step_is_kept_only_on_the_page_of_the_last_paste() {
    let (mut s, r) = letter_page_with_rectangle();
    let second = add_page(&mut s, "Second");
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    let one = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_at("the first paste on page 1", doc(&s), 1, one, (3.33, 6.67));
    let one_again = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_at("the second paste on page 1", doc(&s), 1, one_again, (3.66, 6.34));
    let two = ids_of(&run(&mut s, "edit.paste", json!({"page": second})))[0];
    assert_at("on page 2", doc(&s), second, two, (3.0, 7.0));
    let back = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_at("back on page 1", doc(&s), 1, back, (3.0, 7.0));
    let back_again = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_at("once more on page 1", doc(&s), 1, back_again, (3.33, 6.67));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_paste_at_a_place_counts_for_its_page_and_the_next_on_another_page_is_at_the_old_place() {
    let (mut s, r) = letter_page_with_rectangle();
    let second = add_page(&mut s, "Second");
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    let placed = ids_of(&run(&mut s, "edit.paste", json!({"x": 5.0, "y": 5.0})))[0];
    assert_at("at (5, 5) on page 1", doc(&s), 1, placed, (5.0, 5.0));
    let two = ids_of(&run(&mut s, "edit.paste", json!({"page": second})))[0];
    assert_at("the first paste on page 2", doc(&s), second, two, (3.0, 7.0));
    let two_again = ids_of(&run(&mut s, "edit.paste", json!({"page": second})))[0];
    assert_at("the second paste on page 2", doc(&s), second, two_again, (3.33, 6.67));
    let back = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_at("back on page 1 after page 2", doc(&s), 1, back, (3.0, 7.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn after_a_cut_a_paste_on_another_page_then_one_on_the_cut_page_goes_to_the_old_place_and_the_next_steps() {
    let (mut s, r) = letter_page_with_rectangle();
    let second = add_page(&mut s, "Second");
    run(&mut s, "edit.cut", json!({"ids": [r]}));
    let there = ids_of(&run(&mut s, "edit.paste", json!({"page": second})))[0];
    assert_at("the first paste on page 2", doc(&s), second, there, (3.0, 7.0));
    let back = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_at("the first paste on the page cut from", doc(&s), 1, back, (3.0, 7.0));
    let next = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_at("the next paste on the page cut from", doc(&s), 1, next, (3.33, 6.67));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_paste_on_another_page_than_the_last_goes_to_the_old_place() {
    let (mut s, r) = letter_page_with_rectangle();
    let second = add_page(&mut s, "Second");
    let third = add_page(&mut s, "Third");
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    let on_two = ids_of(&run(&mut s, "edit.paste", json!({"page": second})))[0];
    assert_at("the first paste on page 2", doc(&s), second, on_two, (3.0, 7.0));
    let on_two_again = ids_of(&run(&mut s, "edit.paste", json!({"page": second})))[0];
    assert_at("the second paste on page 2", doc(&s), second, on_two_again, (3.33, 6.67));
    let on_three = ids_of(&run(&mut s, "edit.paste", json!({"page": third})))[0];
    assert_at("the first paste on page 3", doc(&s), third, on_three, (3.0, 7.0));
    let on_one = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_at("on page 1 after page 3", doc(&s), 1, on_one, (3.0, 7.0));
    let on_three_again = ids_of(&run(&mut s, "edit.paste", json!({"page": third})))[0];
    assert_at("back on page 3", doc(&s), third, on_three_again, (3.0, 7.0));
    let on_two_third = ids_of(&run(&mut s, "edit.paste", json!({"page": second})))[0];
    assert_at("back on page 2", doc(&s), second, on_two_third, (3.0, 7.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn shapes_of_another_drawing_pasted_on_two_pages_go_to_their_old_place_on_each() {
    let (mut source, r) = letter_page_with_rectangle();
    run(&mut source, "edit.copy", json!({"ids": [r]}));
    let bytes = fragment_of(&source);
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11.0}));
    let second = add_page(&mut s, "Second");
    run(&mut s, "page.size", json!({"page": second, "width": 8.5, "height": 11.0}));
    s.receive_clipboard(ClipboardOffer::Shapes(&bytes)).unwrap();
    let on_one = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_at("the first paste on page 1", doc(&s), 1, on_one, (3.0, 7.0));
    let on_two = ids_of(&run(&mut s, "edit.paste", json!({"page": second})))[0];
    assert_at("the first paste on page 2", doc(&s), second, on_two, (3.0, 7.0));
    let on_one_again = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_at("back on page 1", doc(&s), 1, on_one_again, (3.0, 7.0));
    let on_two_again = ids_of(&run(&mut s, "edit.paste", json!({"page": second})))[0];
    assert_at("back on page 2", doc(&s), second, on_two_again, (3.0, 7.0));
    assert_eq!(check_session(&s), Ok(()));
}

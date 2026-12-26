//! `shape.link_off_page`: an off-page reference, its partner on another page and the links between them; the double click that goes over; and the join of the
//! drop and the link into one undo step.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::doc::{Document, Owner};
use diacraft_engine::draw::actions::{Dialog, drop_dialog};
use diacraft_engine::draw::double_click::{DoubleClick, followed_link, on_double_click};
use diacraft_engine::draw::links::{self, Target};
use diacraft_engine::draw::{shape_corners, shape_frame};
use serde_json::{Value, json};

use crate::support::odg_build::Dir;
use crate::{blank_session, page_names, run};

/// The masters that are an off-page reference, one for each stencil.
const REFERENCES: [&str; 9] = [
    "off_page_reference",
    "audit.off-page-reference",
    "process-improvement.off-page-reference",
    "tqm.off-page-reference",
    "work-flow-diagram.off-page-reference",
    "sdl.off-page-connector",
    "pe-annotations.off-sheet-label-1",
    "pe-annotations.off-sheet-label-2",
    "pe-annotations.off-sheet-label-3",
];

/// The `ID` of a whole number an answer holds under `key`.
pub(super) fn number(answer: &Value, key: &str) -> u32 {
    u32::try_from(answer[key].as_u64().unwrap_or_else(|| panic!("no `{key}` in {answer}"))).unwrap()
}

pub(super) fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

pub(super) fn drop_at(s: &mut Session, master: &str, page: u32, x: f64, y: f64) -> u32 {
    number(&run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y})), "id")
}

/// A session with one page and a reference at (2, 3) on it.
pub(super) fn with_reference() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_at(&mut s, "off_page_reference", 1, 2.0, 3.0);
    (s, id)
}

pub(super) fn link(s: &mut Session, params: Value) -> Value {
    run(s, "shape.link_off_page", params)
}

/// The rows of the shape's hyperlinks, each with where it goes.
fn targets(s: &Session, page: u32, id: u32) -> Vec<Target> {
    let listed = links::read_links(doc(s), page, id).unwrap();
    listed.iter().map(|l| links::resolve(doc(s), l).unwrap()).collect()
}

fn pin(s: &Session, page: u32, id: u32) -> (f64, f64) {
    let frame = shape_frame(doc(s), page, id).unwrap();
    (frame.pin_x, frame.pin_y)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

/// The text the shape shows.
pub(super) fn text(s: &Session, page: u32, id: u32) -> String {
    diacraft_engine::draw::shown_text_view(doc(s), page, id).unwrap().chars
}

/// The `Value` of the row `User.DiaCraftTwin` of the shape, `None` for a shape with none.
pub(super) fn twin(s: &Session, page: u32, id: u32) -> Option<String> {
    let at = doc(s).find_shape(Owner::Page(page), id)?;
    let shape = doc(s).shape(&at)?;
    let section = shape.sheet.sections.iter().find(|section| section.name.as_str() == "User" && !section.del)?;
    let row = section.rows.iter().find(|row| row.name.as_deref() == Some("DiaCraftTwin") && !row.del)?;
    row.cells.get("Value").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned())
}

/// The master of the shape.
fn master(s: &Session, page: u32, id: u32) -> Option<u32> {
    let at = doc(s).find_shape(Owner::Page(page), id)?;
    doc(s).shape(&at)?.master
}

/// The label of the ticked form of the shape, `None` for a shape with no form.
fn form(s: &Session, page: u32, id: u32) -> Option<String> {
    let forms = ["Outgoing", "Incoming", "Circle", "Arrow"];
    let items = diacraft_engine::draw::actions::menu(doc(s), page, id).unwrap();
    items.into_iter().find(|item| item.checked && forms.contains(&item.label.as_str())).map(|item| item.label)
}

fn refused(s: &mut Session, params: &Value, words: &str) {
    let before = s.document_version().upgrade().unwrap();
    let steps = s.history().unwrap().undo_len();
    let error = s.execute("shape.link_off_page", params).unwrap_err().to_string();
    assert!(error.contains(words), "{params}: {error}");
    assert!(Arc::ptr_eq(&before, &s.document_version().upgrade().unwrap()), "{params}: the drawing changed");
    assert_eq!(s.history().unwrap().undo_len(), steps, "{params}");
}

#[test]
fn a_persons_drop_of_every_reference_asks_for_the_off_page_dialog_and_no_other_shape_does() {
    let mut s = blank_session();
    for master in REFERENCES {
        let id = drop_at(&mut s, master, 1, 3.0, 3.0);
        assert_eq!(drop_dialog(doc(&s), 1, id), Some(Dialog::Own("off_page_reference")), "{master}");
    }
    let process = drop_at(&mut s, "process", 1, 5.0, 3.0);
    assert_eq!(drop_dialog(doc(&s), 1, process), None);
}

#[test]
fn a_new_page_gets_a_partner_at_the_same_place_and_a_link_each_way_in_one_step() {
    let (mut s, id) = with_reference();
    let out = link(&mut s, json!({"id": id, "new_page": "Page-2"}));
    let (to, partner) = (number(&out, "to"), number(&out, "partner"));
    assert_eq!(out["page"], 1, "{out}");
    assert_eq!((out["name"].as_str(), out["made"].as_bool(), out["same_text"].as_bool()), (Some("Page-2"), Some(true), Some(true)), "{out}");
    assert_eq!(page_names(&s), ["Page-1", "Page-2"]);
    assert!(near(pin(&s, to, partner), (2.0, 3.0)), "{:?}", pin(&s, to, partner));
    assert_eq!(targets(&s, 1, id), [Target::Shape { page: to, shape: partner }]);
    assert_eq!(targets(&s, to, partner), [Target::Shape { page: 1, shape: id }]);
    assert_eq!(master(&s, to, partner), master(&s, 1, id));
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Link Off-Page Reference"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(page_names(&s), ["Page-1"]);
    assert_eq!(links::read_links(doc(&s), 1, id).unwrap(), []);
    assert_eq!(twin(&s, 1, id), None);
}

#[test]
fn the_new_page_goes_right_after_the_page_of_the_shape() {
    let (mut s, id) = with_reference();
    run(&mut s, "page.add", json!({"name": "Last"}));
    let out = link(&mut s, json!({"id": id, "page": 1, "new_page": "Next"}));
    assert_eq!(page_names(&s), ["Page-1", "Next", "Last"], "{out}");
}

#[test]
fn a_place_outside_the_other_page_is_moved_in_until_the_whole_shape_is_inside() {
    let mut s = blank_session();
    let id = drop_at(&mut s, "off_page_reference", 1, 8.0, 6.0);
    let to = number(&run(&mut s, "page.add", json!({"name": "Small"})), "id");
    run(&mut s, "page.size", json!({"page": to, "width": 2.0, "height": 2.0}));
    let out = link(&mut s, json!({"id": id, "to": to}));
    assert_eq!((out["made"].as_bool(), out["name"].as_str()), (Some(false), Some("Small")), "{out}");
    let corners = shape_corners(doc(&s), to, number(&out, "partner")).unwrap();
    for corner in corners {
        assert!((-1e-6..=2.0 + 1e-6).contains(&corner.0) && (-1e-6..=2.0 + 1e-6).contains(&corner.1), "{corner:?}");
    }
}

#[test]
fn outgoing_and_incoming_turn_into_each_other_and_circle_and_arrow_stay() {
    let forms = [("Row_1", "Outgoing", "Incoming"), ("Row_2", "Incoming", "Outgoing"), ("Row_3", "Circle", "Circle"), ("Row_4", "Arrow", "Arrow")];
    for (row, from, expected) in forms {
        let (mut s, id) = with_reference();
        run(&mut s, "shape.run_action", json!({"id": id, "row": row}));
        assert_eq!(form(&s, 1, id).as_deref(), Some(from));
        let out = link(&mut s, json!({"id": id, "new_page": "Two"}));
        assert_eq!(form(&s, number(&out, "to"), number(&out, "partner")).as_deref(), Some(expected), "{from}");
    }
}

#[test]
fn every_refusal_says_why_and_leaves_the_drawing_the_document_it_was() {
    let (mut s, id) = with_reference();
    let process = drop_at(&mut s, "process", 1, 5.0, 3.0);
    let back = number(&run(&mut s, "page.add", json!({"name": "Back", "background": true})), "id");
    refused(&mut s, &json!({"id": process, "new_page": "Two"}), "not an off-page reference");
    refused(&mut s, &json!({"id": id}), "one of `to` and `new_page`");
    refused(&mut s, &json!({"id": id, "to": 9, "new_page": "Two"}), "one of `to` and `new_page`");
    refused(&mut s, &json!({"id": id, "to": back}), "background page");
    refused(&mut s, &json!({"id": id, "to": 1}), "the shape is on");
    refused(&mut s, &json!({"id": id, "to": 99}), "no page 99");
    refused(&mut s, &json!({"id": id, "new_page": "x".repeat(32)}), "31");
    refused(&mut s, &json!({"id": id, "new_page": "   "}), "empty");
    refused(&mut s, &json!({"id": id, "new_page": "page-1"}), "another page has this name");
    refused(&mut s, &json!({"id": id, "to": 1, "partner": false, "links": false}), "the shape is on");
    refused(&mut s, &json!({"id": id, "new_page": "Two", "partner": false, "same_text": true}), "`same_text`");
    let other = number(&run(&mut s, "page.add", json!({"name": "Other"})), "id");
    refused(&mut s, &json!({"id": id, "to": other, "partner": false, "links": false}), "nothing to do");
}

#[test]
fn a_shape_on_a_locked_layer_is_refused() {
    let (mut s, id) = with_reference();
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [id], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
    refused(&mut s, &json!({"id": id, "new_page": "Two"}), "locked");
}

#[test]
fn both_boxes_off_with_a_new_page_only_makes_the_page() {
    let (mut s, id) = with_reference();
    let out = link(&mut s, json!({"id": id, "new_page": "Two", "partner": false, "links": false}));
    assert_eq!(out["partner"], Value::Null, "{out}");
    assert_eq!(page_names(&s), ["Page-1", "Two"]);
    assert_eq!(links::read_links(doc(&s), 1, id).unwrap(), []);
    assert_eq!(doc(&s).page(number(&out, "to")).unwrap().shapes.len(), 0);
}

#[test]
fn without_a_partner_the_shape_links_the_page_and_the_other_page_stays_as_it_was() {
    let (mut s, id) = with_reference();
    let to = number(&run(&mut s, "page.add", json!({"name": "Two"})), "id");
    drop_at(&mut s, "process", to, 3.0, 3.0);
    let before = doc(&s).page(to).unwrap().shapes.clone();
    let out = link(&mut s, json!({"id": id, "to": to, "partner": false}));
    assert_eq!((out["partner"].clone(), out["same_text"].as_bool()), (Value::Null, Some(false)), "{out}");
    assert_eq!(targets(&s, 1, id), [Target::Page { page: to }]);
    assert!(doc(&s).page(to).unwrap().shapes == before);
    assert_eq!(twin(&s, 1, id), None);
}

#[test]
fn a_link_that_is_there_already_is_not_added_twice() {
    let (mut s, id) = with_reference();
    let to = number(&run(&mut s, "page.add", json!({"name": "Two"})), "id");
    link(&mut s, json!({"id": id, "to": to, "partner": false}));
    link(&mut s, json!({"id": id, "to": to, "partner": false}));
    assert_eq!(targets(&s, 1, id), [Target::Page { page: to }]);
}

#[test]
fn with_the_same_text_each_of_the_two_names_the_other_and_the_partner_has_the_text() {
    let (mut s, id) = with_reference();
    run(&mut s, "shape.set_text", json!({"id": id, "text": "A"}));
    let out = link(&mut s, json!({"id": id, "new_page": "Page-2"}));
    let (to, partner) = (number(&out, "to"), number(&out, "partner"));
    assert_eq!(twin(&s, 1, id), Some(format!("{to}/{partner}")));
    assert_eq!(twin(&s, to, partner), Some(format!("1/{id}")));
    assert_eq!((text(&s, 1, id).as_str(), text(&s, to, partner).as_str()), ("A", "A"));
}

#[test]
fn without_the_same_text_there_is_no_pair_and_the_partner_is_empty() {
    let (mut s, id) = with_reference();
    run(&mut s, "shape.set_text", json!({"id": id, "text": "A"}));
    let out = link(&mut s, json!({"id": id, "new_page": "Page-2", "same_text": false}));
    let (to, partner) = (number(&out, "to"), number(&out, "partner"));
    assert_eq!(out["same_text"], false, "{out}");
    assert_eq!((twin(&s, 1, id), twin(&s, to, partner)), (None, None));
    assert_eq!(text(&s, to, partner), "");
}

#[test]
fn a_partner_of_a_resized_reference_has_the_size_of_the_master() {
    let (mut s, id) = with_reference();
    let drop_size = shape_frame(doc(&s), 1, id).unwrap();
    run(&mut s, "shape.resize", json!({"id": id, "x": 1.0, "y": 1.0, "width": 2.0, "height": 2.0}));
    let out = link(&mut s, json!({"id": id, "new_page": "Two"}));
    let made = shape_frame(doc(&s), number(&out, "to"), number(&out, "partner")).unwrap();
    assert!(near((made.width, made.height), (drop_size.width, drop_size.height)), "{made:?}");
}

#[test]
fn a_reference_of_each_stencil_gets_a_partner_of_the_same_master_and_a_double_click_goes_over() {
    for name in REFERENCES {
        let mut s = blank_session();
        let id = drop_at(&mut s, name, 1, 3.0, 3.0);
        assert_eq!(on_double_click(doc(&s), 1, id), DoubleClick::EditText, "{name} before the link");
        let out = link(&mut s, json!({"id": id, "new_page": "Two"}));
        let (to, partner) = (number(&out, "to"), number(&out, "partner"));
        assert!(master(&s, 1, id).is_some(), "{name}");
        assert_eq!(master(&s, to, partner), master(&s, 1, id), "{name}");
        assert_eq!(on_double_click(doc(&s), 1, id), DoubleClick::FollowLink, "{name}");
        assert_eq!(on_double_click(doc(&s), to, partner), DoubleClick::FollowLink, "{name}");
    }
}

#[test]
fn the_link_to_a_shape_of_the_list_counts_and_else_the_first() {
    let (mut s, id) = with_reference();
    let to = number(&run(&mut s, "page.add", json!({"name": "Two"})), "id");
    let other = drop_at(&mut s, "off_page_reference", to, 1.0, 1.0);
    let name = doc(&s).shape(&doc(&s).find_shape(Owner::Page(to), other).unwrap()).unwrap().name.clone().unwrap();
    let rows = json!([{"description": "page", "sub_address": "Two"}, {"description": "shape", "sub_address": format!("Two/{name}")}]);
    run(&mut s, "hyperlink.set", json!({"id": id, "page": 1, "links": rows}));
    assert_eq!(followed_link(doc(&s), 1, id).as_deref(), Some("Row_2"));
    run(&mut s, "hyperlink.set", json!({"id": id, "page": 1, "links": [{"description": "page", "sub_address": "Two"}]}));
    assert_eq!(followed_link(doc(&s), 1, id).as_deref(), Some("Row_3"), "a new link takes no number of a row that the same set takes away");
}

#[test]
fn a_double_click_without_a_link_to_a_page_that_is_there_opens_the_text() {
    let (mut s, id) = with_reference();
    let out = link(&mut s, json!({"id": id, "new_page": "Two"}));
    let to = number(&out, "to");
    run(&mut s, "page.delete", json!({"id": to}));
    assert_eq!(on_double_click(doc(&s), 1, id), DoubleClick::EditText, "the page is gone");
    let web = drop_at(&mut s, "off_page_reference", 1, 5.0, 3.0);
    run(&mut s, "hyperlink.set", json!({"id": web, "page": 1, "links": [{"address": "https://example.org/", "description": "web"}]}));
    assert_eq!(on_double_click(doc(&s), 1, web), DoubleClick::EditText, "a web address alone");
    let process = drop_at(&mut s, "process", 1, 7.0, 3.0);
    run(&mut s, "hyperlink.set", json!({"id": process, "page": 1, "links": [{"sub_address": "Page-1", "description": "page"}]}));
    assert_eq!(on_double_click(doc(&s), 1, process), DoubleClick::EditText, "no off-page reference");
}

#[test]
fn saved_as_each_format_and_opened_again_the_links_and_the_pair_lead_to_the_shapes() {
    for file in ["pair.diacraft", "pair.vsdx", "pair.odg"] {
        let dir = Dir::new();
        let (mut s, id) = with_reference();
        link(&mut s, json!({"id": id, "new_page": "Page-2"}));
        run(&mut s, "file.save_as", json!({"path": dir.path(file)}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": dir.path(file)}));
        let pages: Vec<u32> = doc(&again).pages.iter().map(|page| page.id).collect();
        let shape = |page: u32| doc(&again).page(page).unwrap().shapes.get(0).unwrap().id;
        let (first, second) = (pages[0], pages[1]);
        let (a, b) = (shape(first), shape(second));
        assert_eq!(targets(&again, first, a), [Target::Shape { page: second, shape: b }], "{file}");
        assert_eq!(targets(&again, second, b), [Target::Shape { page: first, shape: a }], "{file}");
        assert_eq!(twin(&again, first, a), Some(format!("{second}/{b}")), "{file}");
        assert_eq!(twin(&again, second, b), Some(format!("{first}/{a}")), "{file}");
    }
}

/// The history of a drop and a link, and the document as it was between the two.
fn dropped_and_linked() -> (Session, Option<Document>, Arc<Document>) {
    let mut s = blank_session();
    let start = s.document().cloned();
    let id = drop_at(&mut s, "off_page_reference", 1, 2.0, 3.0);
    let after_drop = s.document_version().upgrade().unwrap();
    link(&mut s, json!({"id": id, "new_page": "Page-2"}));
    (s, start, after_drop)
}

#[test]
fn a_drop_and_its_link_join_into_one_step_named_as_the_drop() {
    let (mut s, start, after_drop) = dropped_and_linked();
    let history = s.history().unwrap();
    let (steps, bytes) = (history.undo_len(), history.undo_bytes());
    assert!(s.join_newest_step(&after_drop));
    let history = s.history().unwrap();
    assert_eq!((history.undo_len(), history.undo_bytes()), (steps - 1, bytes));
    assert_eq!(history.next_undo_label(), Some("Drop On Page"));
    run(&mut s, "edit.undo", json!({}));
    assert!(s.document().cloned() == start);
}

#[test]
fn a_step_with_another_edit_between_or_with_no_step_under_it_is_not_joined() {
    let (mut s, _, after_drop) = dropped_and_linked();
    run(&mut s, "shape.set_text", json!({"id": 1, "text": "between"}));
    let steps = s.history().unwrap().undo_len();
    assert!(!s.join_newest_step(&after_drop));
    assert_eq!(s.history().unwrap().undo_len(), steps);

    let mut alone = blank_session();
    let before = alone.document_version().upgrade().unwrap();
    drop_at(&mut alone, "off_page_reference", 1, 2.0, 3.0);
    assert_eq!(alone.history().unwrap().undo_len(), 1);
    assert!(!alone.join_newest_step(&before));
    assert_eq!(alone.history().unwrap().undo_len(), 1);
}

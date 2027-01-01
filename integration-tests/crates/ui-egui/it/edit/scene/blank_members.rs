//! A member of a group that has no path, no words and no picture is met by no click: the member behind it is. One with words and no path is met at its words, not in
//! its box. Every click is a real press on the canvas of the window.

use diacraft_engine::doc::Owner;
use diacraft_engine::draw::shape_corners;
use serde_json::json;

use crate::edit::text::editing::{click_at, edit_window};
use crate::support::{Rest, Window, run_command};

fn window() -> Window {
    // Tall, so that the page's middle is on the canvas at 400%.
    let mut w = edit_window([1280.0, 2200.0]);
    run_command(&mut w, "view.zoom", json!({"percent": 400}));
    w
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// Runs the engine's command `id` on the page of the window, and gives the `id` it answers.
fn made(w: &mut Window, id: &str, mut params: serde_json::Value) -> u32 {
    params["page"] = json!(page_id(w));
    let answer = w.state_mut().execute(id, &params).unwrap();
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// Drops `master` in the middle of the page.
fn dropped(w: &mut Window, master: &str) -> u32 {
    made(w, "shape.drop", json!({"master": master, "x": 5.5, "y": 4.25}))
}

/// The `ID`s of the members of shape `id`, in the group's order: a later one is in front of an earlier one.
fn members(w: &Window, id: u32) -> Vec<u32> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(page_id(w)), id).unwrap();
    doc.shape(&at).unwrap().children.iter().map(|member| member.id).collect()
}

/// The middle of the box of shape `id`, on the page.
fn middle(w: &Window, id: u32) -> (f64, f64) {
    let c = shape_corners(w.state().session().document().unwrap(), page_id(w), id).unwrap();
    ((c[0].0 + c[2].0) / 2.0, (c[0].1 + c[2].1) / 2.0)
}

/// More than half a second of frames, so that the next press is not the second of a double click, and a click at `(x, y)`: what is selected after it.
fn click(w: &mut Window, (x, y): (f64, f64)) -> Vec<u32> {
    for _ in 0..40 {
        w.step();
    }
    click_at(w, x, y);
    w.state().selection().to_vec()
}

/// Nothing selected, two clicks at `place`: what is selected after each.
fn two_clicks(w: &mut Window, place: (f64, f64)) -> (Vec<u32>, Vec<u32>) {
    run_command(w, "edit.select", json!({"ids": []}));
    (click(w, place), click(w, place))
}

/// The label of a pin marking has no path and lies in front of its marker, with its words beside it, and the second number is hidden: a second click on the marker takes the marker.
#[test]
fn a_second_click_on_the_marker_of_a_pin_marking_takes_the_marker() {
    let mut w = window();
    let dot = dropped(&mut w, "pin-marking.dot-1");
    let marker = members(&w, dot)[0];
    let spot = middle(&w, marker);
    let (one, two) = two_clicks(&mut w, spot);
    assert_eq!(one, [dot], "the first click takes the group");
    assert_eq!(two, [marker], "the second the marker, not a label in front of it that shows nothing there");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The middle of the block of words of shape `id`, on the page.
fn words_of(w: &mut Window, id: u32) -> (f64, f64) {
    let page = page_id(w);
    let answer = w.state_mut().execute("text.block", &json!({"id": id, "page": page})).unwrap();
    let corner = |i: usize| (answer["corners"][i][0].as_f64().unwrap(), answer["corners"][i][1].as_f64().unwrap());
    let (a, c) = (corner(0), corner(2));
    ((a.0 + c.0) / 2.0, (a.1 + c.1) / 2.0)
}

/// The label of a pin marking has words and no path, beside the marker: it is met at its words, and not in its box over the marker. With blanks for words it is met nowhere.
#[test]
fn a_label_is_met_at_the_words_it_shows_and_nowhere_while_they_are_blanks() {
    let mut w = window();
    let dot = dropped(&mut w, "pin-marking.dot-1");
    let parts = members(&w, dot);
    let (marker, label) = (parts[0], *parts.last().unwrap());
    let (spot, words) = (middle(&w, marker), words_of(&mut w, label));
    assert_eq!(two_clicks(&mut w, words), (vec![dot], vec![label]), "a click on the words the label is dropped with");
    let page = page_id(&w);
    for (text, at_words, what) in [("North", (vec![dot], vec![label]), "with words"), ("   ", (vec![], vec![]), "with blanks")] {
        run_command(&mut w, "shape.set_text", json!({"id": label, "page": page, "text": text}));
        assert_eq!(two_clicks(&mut w, words), at_words, "a click on the words of the label {what}");
        assert_eq!(two_clicks(&mut w, spot), (vec![dot], vec![marker]), "a click on the marker, the label {what}");
    }
    // It is still a member that a program or Drawing Explorer selects.
    run_command(&mut w, "edit.select", json!({"ids": [label]}));
    assert_eq!(w.state().selection(), [label]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A member that is itself a group, with nothing of its own and no part that is seen, is not met in its box: the member behind it is. A part of it that shows again is met where it is.
#[test]
fn a_member_group_with_nothing_to_see_is_not_met_in_its_box() {
    let mut w = window();
    let rectangle = |w: &mut Window, a: [f64; 2], b: [f64; 2]| made(w, "shape.draw", json!({"tool": "rectangle", "points": [a, b]}));
    let behind = rectangle(&mut w, [4.5, 3.5], [6.5, 5.0]);
    let left = rectangle(&mut w, [5.0, 4.0], [5.2, 4.5]);
    let right = rectangle(&mut w, [5.8, 4.0], [6.0, 4.5]);
    let inner = made(&mut w, "shape.group", json!({"ids": [left, right]}));
    let outer = made(&mut w, "shape.group", json!({"ids": [behind, inner]}));
    let page = page_id(&w);
    let show = |w: &mut Window, id: u32, hidden: &str| {
        run_command(w, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Geometry1.NoShow", "formula": hidden, "force": true}));
    };
    show(&mut w, left, "TRUE");
    show(&mut w, right, "TRUE");
    let between = (5.5, 4.25);
    let (one, two) = two_clicks(&mut w, between);
    assert_eq!((one, two), (vec![outer], vec![behind]), "the inner group shows nothing");
    show(&mut w, left, "FALSE");
    let (_, two) = two_clicks(&mut w, between);
    assert_eq!(two, [behind], "between the parts of the inner group");
    let (_, two) = two_clicks(&mut w, (5.1, 4.25));
    assert_eq!(two, [inner], "on a part of the inner group that shows");
    assert_eq!(w.state().ui_panics(), 0);
}

//! The marker on a shape with a page of its own: where it stands, what a press, a finger, the keyboard and Presentation Mode do with it.

use egui::accesskit::Role;
use egui::{CursorIcon, Key, Modifiers, Pos2, Vec2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use super::drawing::{drag_from, drawn, execute, marker, on_view, page_named, process_window, rect, screen_box, select, shape, undo_label, zoom};
use crate::canvas::touch::{Hand, settle};
use crate::edit::text::editing::{at, frame_of, key};
use crate::support::{Rest, TempDir, Window, click, move_to};

/// A window with one shape at the middle of page 1 that leads to a second page, nothing selected. → the window and the shape.
fn marked_shape() -> (Window, u32) {
    let mut w = process_window();
    let id = shape(&mut w, "rectangle", (4.0, 5.0), "Pick");
    execute(&mut w, "process.create_subprocess", json!({"id": id, "page": 1}));
    select(&mut w, &[]);
    (w, id)
}

fn middle(w: &Window, id: u32) -> Pos2 {
    rect(w, &marker(id)).center()
}

#[track_caller]
fn near(got: Pos2, want: Pos2) {
    assert!((got - want).length() < 0.6, "at {got:?}, want {want:?}");
}

/// The marker is 14 by 14 points, at every zoom.
#[track_caller]
fn square_of_14(w: &Window, id: u32) {
    let size = rect(w, &marker(id)).size();
    assert!((size - Vec2::splat(14.0)).length() < 0.01, "{size:?}");
}

#[test]
fn the_marker_stands_10_points_inside_the_lower_right_corner_at_100_percent() {
    let (w, id) = marked_shape();
    let shape = screen_box(&w, id);
    near(middle(&w, id), shape.right_bottom() - vec2(10.0, 10.0));
    square_of_14(&w, id);
}

#[test]
fn at_25_percent_the_marker_stands_right_of_the_small_box() {
    let (mut w, id) = marked_shape();
    zoom(&mut w, 25);
    let shape = screen_box(&w, id);
    assert!(shape.width() < 48.0, "{shape:?}");
    near(middle(&w, id), shape.right_bottom() + vec2(10.0, -7.0));
    square_of_14(&w, id);
}

#[test]
fn a_click_on_the_marker_opens_the_page_and_selects_nothing() {
    let (mut w, id) = marked_shape();
    let on = middle(&w, id);
    click(&mut w, on);
    w.rest();
    assert_eq!(on_view(&mut w), page_named(&w, "Pick"));
    assert_eq!(undo_label(&w), "Go To Page");
    execute(&mut w, "edit.undo", json!({}));
    assert_eq!(on_view(&mut w), 1);
    assert!(!w.state().selection().contains(&id), "the click selected nothing");
}

#[test]
fn a_press_on_the_marker_let_go_beside_it_keeps_the_selection_and_opens_nothing() {
    let (mut w, id) = marked_shape();
    let other = shape(&mut w, "rectangle", (8.0, 3.0), "Other");
    select(&mut w, &[other]);
    let on = middle(&w, id);
    // Pressed at the edge of the 24 point square and let go 3 points past it: too little to be a drag.
    drag_from(&mut w, on + vec2(11.0, 0.0), on + vec2(14.0, 0.0), Modifiers::NONE);
    assert_eq!(on_view(&mut w), 1);
    assert_eq!(w.state().selection(), [other], "the press selected nothing");
}

#[test]
fn a_click_on_the_marker_answers_with_ctrl_held_too() {
    let (mut w, id) = marked_shape();
    let other = shape(&mut w, "rectangle", (8.0, 3.0), "Other");
    select(&mut w, &[other]);
    let on = middle(&w, id);
    drag_from(&mut w, on, on, Modifiers::COMMAND);
    assert_eq!(on_view(&mut w), page_named(&w, "Pick"));
}

#[test]
fn a_click_at_25_percent_on_the_marker_outside_the_box_opens_the_page() {
    let (mut w, id) = marked_shape();
    zoom(&mut w, 25);
    let on = middle(&w, id);
    click(&mut w, on);
    w.rest();
    assert_eq!(on_view(&mut w), page_named(&w, "Pick"));
}

#[test]
fn a_drag_from_the_marker_moves_the_shape_and_opens_nothing() {
    let (mut w, id) = marked_shape();
    let before = frame_of(&w, id);
    let on = middle(&w, id);
    drag_from(&mut w, on, on + vec2(96.0, 0.0), Modifiers::NONE);
    assert_eq!(on_view(&mut w), 1);
    let after = frame_of(&w, id);
    assert!((after.0 - before.0 - 1.0).abs() < 0.1 && (after.1 - before.1).abs() < 0.1, "{before:?} to {after:?}");
    assert_eq!(w.state().selection(), [id]);
}

#[test]
fn a_drag_from_the_marker_outside_the_box_moves_the_shape_by_what_the_pointer_moved() {
    let (mut w, id) = marked_shape();
    zoom(&mut w, 25);
    let before = frame_of(&w, id);
    let on = middle(&w, id);
    drag_from(&mut w, on, on + vec2(48.0, 0.0), Modifiers::NONE);
    let after = frame_of(&w, id);
    assert!((after.0 - before.0 - 2.0).abs() < 0.2 && (after.1 - before.1).abs() < 0.2, "{before:?} to {after:?}");
    assert_eq!(on_view(&mut w), 1);
}

#[test]
fn a_selection_handle_under_the_pointer_wins() {
    let (mut w, id) = marked_shape();
    select(&mut w, &[id]);
    // The lower right handle: its middle is at the corner of the box, which is in the marker's 24 point square.
    let corner = screen_box(&w, id).right_bottom() - vec2(0.5, 0.5);
    let before = frame_of(&w, id);
    drag_from(&mut w, corner, corner + vec2(48.0, 48.0), Modifiers::NONE);
    assert_eq!(on_view(&mut w), 1);
    assert!(frame_of(&w, id).2 > before.2 + 0.2, "the shape was sized");
}

#[test]
fn a_right_press_on_the_marker_opens_no_page() {
    let (mut w, id) = marked_shape();
    let on = middle(&w, id);
    move_to(&mut w, on);
    for pressed in [true, false] {
        crate::support::input(
            &mut w,
            egui::Event::PointerButton { pos: on, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE },
        );
    }
    w.rest();
    assert_eq!(on_view(&mut w), 1);
    assert_eq!(w.state().selection(), [id], "the shape's menu");
}

#[test]
fn a_finger_tap_on_the_marker_opens_the_page() {
    let (mut w, id) = marked_shape();
    let on = middle(&w, id);
    let mut hand = Hand::new();
    hand.down(&mut w, 1, on);
    hand.up(&mut w, 1, on);
    settle(&mut w);
    assert_eq!(on_view(&mut w), page_named(&w, "Pick"));
}

#[test]
fn pointing_at_the_marker_shows_the_hand_and_the_name_of_the_page() {
    let (mut w, id) = marked_shape();
    let on = middle(&w, id);
    for _ in 0..3 {
        move_to(&mut w, on);
    }
    for _ in 0..90 {
        w.step();
    }
    assert_eq!(w.output().platform_output.cursor_icon, CursorIcon::PointingHand);
    // The marker's own link says these words too; the tip is the node that is no link.
    let tipped = w.query_all_by_label_contains("Open page \"Pick\"").any(|node| node.accesskit_node().role() != Role::Link);
    assert!(tipped, "a tip names the page");
}

#[test]
fn the_marker_is_a_link_named_for_its_page_with_the_shapes_text() {
    let (mut w, id) = marked_shape();
    w.step();
    let link = w.get_by_role_and_label(Role::Link, "Open page \"Pick\"");
    assert_eq!(link.accesskit_node().description().unwrap_or_default(), "Pick");
    assert!(drawn(&w, &marker(id)));
}

#[test]
fn enter_on_the_marker_of_a_selected_shape_opens_the_page() {
    let (mut w, id) = marked_shape();
    select(&mut w, &[id]);
    w.get_by_role_and_label(Role::Link, "Open page \"Pick\"").focus();
    w.step();
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(on_view(&mut w), page_named(&w, "Pick"));
}

#[test]
fn space_on_the_marker_opens_the_page_too() {
    let (mut w, id) = marked_shape();
    select(&mut w, &[id]);
    w.get_by_role_and_label(Role::Link, "Open page \"Pick\"").focus();
    w.step();
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(on_view(&mut w), page_named(&w, "Pick"));
}

#[test]
fn a_link_to_a_page_that_is_gone_shows_no_marker() {
    let (mut w, id) = marked_shape();
    let page = page_named(&w, "Pick");
    execute(&mut w, "page.delete", json!({"id": page}));
    assert!(!drawn(&w, &marker(id)));
}

#[test]
fn a_shape_on_a_hidden_layer_has_no_marker() {
    let (mut w, id) = marked_shape();
    execute(&mut w, "layer.add", json!({"name": "Back"}));
    execute(&mut w, "layer.assign", json!({"ids": [id], "layers": ["Back"]}));
    assert!(drawn(&w, &marker(id)));
    execute(&mut w, "layer.set", json!({"layer": "Back", "visible": false}));
    assert!(!drawn(&w, &marker(id)));
}

#[test]
fn a_comment_marker_and_a_sub_process_marker_on_one_shape_both_answer() {
    let (mut w, id) = marked_shape();
    execute(&mut w, "comment.add", json!({"id": id, "page": 1, "text": "Check"}));
    select(&mut w, &[]);
    let listed = execute(&mut w, "comment.list", json!({"details": true}));
    let anchor = &listed["comments"][0]["anchor"];
    // The comment's marker stands 10 points right of its anchor and 10 above it.
    let comment = at(&w, anchor["x"].as_f64().unwrap(), anchor["y"].as_f64().unwrap()) + vec2(10.0, -10.0);
    click(&mut w, comment);
    w.rest();
    assert!(w.state().window_state()["panes"].to_string().contains("comments"), "the comment answered");
    assert_eq!(on_view(&mut w), 1);
    let on = middle(&w, id);
    click(&mut w, on);
    w.rest();
    assert_eq!(on_view(&mut w), page_named(&w, "Pick"), "and so does the sub-process marker");
}

#[test]
fn follow_link_takes_the_name_of_a_row() {
    let (mut w, id) = marked_shape();
    execute(&mut w, "hyperlink.add", json!({"ids": [id], "page": 1, "links": [{"address": "https://example.com/", "default": true}]}));
    let listed = execute(&mut w, "process.subprocesses", json!({"page": 1}));
    let link = listed["shapes"][0]["link"].as_str().unwrap().to_owned();
    execute(&mut w, "window.followLink", json!({"id": id, "link": link}));
    assert_eq!(on_view(&mut w), page_named(&w, "Pick"));
}

#[test]
fn the_marker_is_not_in_an_exported_picture() {
    let dir = TempDir::new("subprocess-export");
    let mut w = process_window();
    let id = shape(&mut w, "rectangle", (4.0, 5.0), "Pick");
    let export = |w: &mut Window, name: &str| {
        let path = dir.file(name);
        execute(w, "file.export", json!({"path": path.to_str().unwrap(), "page": 1}));
        std::fs::read(path).unwrap()
    };
    let plain = export(&mut w, "plain.png");
    execute(&mut w, "process.create_subprocess", json!({"id": id, "page": 1}));
    assert!(drawn(&w, &marker(id)));
    assert_eq!(export(&mut w, "marked.png"), plain);
}

#[test]
fn a_click_on_the_marker_in_presentation_mode_opens_the_page() {
    let (mut w, id) = marked_shape();
    execute(&mut w, "window.presentation", json!({"on": true}));
    w.step();
    w.rest();
    let on = middle(&w, id);
    click(&mut w, on);
    w.rest();
    assert_eq!(w.state().window_state()["presentation"]["page"].as_u64(), Some(u64::from(page_named(&w, "Pick"))));
}

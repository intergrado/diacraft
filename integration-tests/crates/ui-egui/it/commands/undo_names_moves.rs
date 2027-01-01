//! The names of the steps a person's moves, sizes, turns and drawings make: the handles are dragged, the keys pressed, the fields of
//! Size & Position typed into and the ribbon's buttons pressed, as a person would.

use diacraft_ui_egui::theme::select as marks;
use egui::{Key, Modifiers, vec2};
use serde_json::json;

use crate::commands::reverse_ends::ends;
use crate::edit::text::editing::{at, drag_with, edit_window, frame_of, key, shape_ids, type_text};
use crate::files::saving::{ctrl, ctrl_shift};
use crate::support::{Rest, Window, click, drag, press, run_command};

fn last(w: &Window) -> String {
    w.state().session().history().and_then(|h| h.next_undo_label()).unwrap_or_default().to_owned()
}

/// Drops the master `master` with its middle at (`x`, `y`) and answers its `ID`.
fn drop_at(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    run_command(w, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    *shape_ids(w).last().unwrap()
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

/// Two rectangles side by side, both selected.
fn two_rectangles() -> (Window, u32, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, b) = (drop_at(&mut w, "rectangle", 3.0, 6.0), drop_at(&mut w, "rectangle", 6.0, 6.0));
    select(&mut w, &[a, b]);
    (w, a, b)
}

/// The middle of the shape `id`, on the page.
fn middle(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

/// Drags the shape `id` by its middle, `dx` inches to the right.
fn drag_shape(w: &mut Window, id: u32, dx: f64) {
    let (x, y) = middle(w, id);
    drag_with(w, (x, y), (x + dx, y), Modifiers::NONE);
}

#[test]
fn a_drag_and_an_arrow_key_name_move_objects_for_several_and_move_object_for_one() {
    let (mut w, a, _) = two_rectangles();
    drag_shape(&mut w, a, 0.5);
    assert_eq!(last(&w), "Move Objects", "a drag of two");
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(last(&w), "Move Objects", "Right Arrow on two");
    select(&mut w, &[a]);
    drag_shape(&mut w, a, 0.5);
    assert_eq!(last(&w), "Move Object", "a drag of one");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Drags the corner handle at the upper right of the box of `ids` by (30, -20) points. The box of several shapes stands off their joint box, its handles with it.
fn drag_corner(w: &mut Window, ids: &[u32]) {
    let boxes: Vec<_> = ids.iter().map(|id| frame_of(w, *id)).collect();
    let right = boxes.iter().map(|(x, _, width, _)| x + width).fold(f64::MIN, f64::max);
    let top = boxes.iter().map(|(_, y, _, height)| y + height).fold(f64::MIN, f64::max);
    let off = if ids.len() > 1 { marks::BOX_MARGIN } else { 0.0 };
    let corner = at(w, right, top) + vec2(off, -off);
    drag(w, corner, vec2(30.0, -20.0));
    w.rest();
}

/// A corner handle of one is Size Object and of both Size Objects, and the rotation handle is Rotate Shape.
#[test]
fn the_handles_name_size_object_and_rotate_shape() {
    let (mut w, a, b) = two_rectangles();
    select(&mut w, &[a]);
    drag_corner(&mut w, &[a]);
    assert_eq!(last(&w), "Size Object", "a corner of one");
    select(&mut w, &[a, b]);
    drag_corner(&mut w, &[a, b]);
    assert_eq!(last(&w), "Size Objects", "a corner of both");
    select(&mut w, &[a]);
    let (x, y, width, height) = frame_of(&w, a);
    // The rotation handle stands 36 points above the middle of the top side.
    let grip = at(&w, x + width / 2.0, y + height) - vec2(0.0, 36.0);
    drag(&mut w, grip, vec2(40.0, 12.0));
    w.rest();
    assert_eq!(last(&w), "Rotate Shape");
    assert_eq!(w.state().ui_panics(), 0);
}

fn click_on(w: &mut Window, name: &str) {
    let to = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, to);
    w.rest();
}

/// Types `text` over what the field `name` holds and presses Enter.
fn type_in(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
    key(w, Key::Enter, Modifiers::NONE);
}

fn open_size_position(w: &mut Window) {
    run_command(w, "window.pane", json!({"pane": "size_position", "shown": true}));
}

#[test]
fn the_fields_of_size_and_position_name_the_kind_of_the_shapes() {
    let (mut w, a, _) = two_rectangles();
    select(&mut w, &[a]);
    open_size_position(&mut w);
    for (field, text) in [("width", "2.5"), ("height", "1.75"), ("x", "3.5"), ("y", "7"), ("angle", "30")] {
        type_in(&mut w, &format!("pane.size.{field}"), text);
        assert_eq!(last(&w), "Size & Position 2-D", "{field}");
    }
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 2.0], [4.0, 2.0]]}));
    let drawn = *shape_ids(&w).last().unwrap();
    select(&mut w, &[drawn]);
    for (field, text) in [("begin_x", "1.5"), ("length", "3.5"), ("angle", "10")] {
        type_in(&mut w, &format!("pane.size.{field}"), text);
        assert_eq!(last(&w), "Size & Position 1-D", "{field}");
    }
    select(&mut w, &[a, drawn]);
    type_in(&mut w, "pane.size.x", "5");
    assert_eq!(last(&w), "Size & Position", "a rectangle and a line");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_connector_tool_is_drop_on_page_and_its_end_dragged_is_size_object() {
    let (mut w, a, b) = two_rectangles();
    select(&mut w, &[]);
    press(&mut w, "ribbon.Home.ConnectorTool");
    w.rest();
    let (from, to) = (middle(&w, a), middle(&w, b));
    drag_with(&mut w, from, to, Modifiers::NONE);
    assert_eq!(last(&w), "Drop On Page", "drawn from one to the other");
    let connector = *shape_ids(&w).last().unwrap();
    press(&mut w, "ribbon.Home.PointerTool");
    select(&mut w, &[connector]);
    let end = ends(&w, connector).1;
    drag_with(&mut w, end, (end.0 + 0.5, end.1 - 1.5), Modifiers::NONE);
    assert_eq!(last(&w), "Size Object", "its end onto empty paper");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Groups `ids` and answers the group's `ID`.
fn group(w: &mut Window, ids: &[u32]) -> u32 {
    let answer = w.state_mut().execute("shape.group", &json!({"ids": ids})).unwrap();
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn ungroup_by_its_key_and_insert_container_take_their_names() {
    let (mut w, a, b) = two_rectangles();
    let c = drop_at(&mut w, "rectangle", 3.0, 3.0);
    let d = drop_at(&mut w, "rectangle", 6.0, 3.0);
    let (first, second) = (group(&mut w, &[a, b]), group(&mut w, &[c, d]));
    select(&mut w, &[first, second]);
    key(&mut w, Key::U, ctrl_shift());
    assert_eq!(last(&w), "Ungroup", "two groups");
    select(&mut w, &[]);
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    press(&mut w, "ribbon.Insert.ContainerGallery");
    w.rest();
    press(&mut w, "menu.container.frame");
    w.rest();
    assert_eq!(last(&w), "Drop Container", "nothing selected");
    assert_eq!(w.state().ui_panics(), 0);
}

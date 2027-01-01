//! Select All takes the guides of the page too (with its vector V27; `docs/commands/page.md`, "Shapes and guides selected together"): Delete, the arrow keys, a drag, Copy,
//! Cut and Duplicate take both, and a command for shapes does to the shapes what it does without guides.

use diacraft_doc::ShapeType;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::guides::guides::{add_guide, bounds, guides, held_to, near, page_id, rectangle_and_guide, undo};
use crate::edit::text::editing::{click_at, drag_tile_to, drag_with, edit_window, key, shape_ids};
use crate::support::{Rest, Window, run_command};

/// A shape's place on the page and the words of its fill.
type PlaceAndFill = ((f64, f64, f64, f64), Option<String>);

fn select_all(w: &mut Window) {
    key(w, Key::A, Modifiers::COMMAND);
}

fn put(w: &mut Window, x: f64, y: f64) -> u32 {
    let page = page_id(w);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
}

/// The shapes of page 1 that are no guides.
fn drawn(w: &Window) -> Vec<u32> {
    let doc = w.state().session().document().unwrap();
    doc.pages.get(0).unwrap().shapes.iter().filter(|s| s.kind != ShapeType::Guide).map(|s| s.id).collect()
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

fn label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

#[test]
fn v27_ctrl_a_takes_the_guide_with_three_shapes_and_delete_removes_all_four_in_one_step() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = [put(&mut w, 2.0, 2.0), put(&mut w, 5.0, 3.0), put(&mut w, 7.0, 6.0)];
    let guide = add_guide(&mut w, "vertical", 4.0);
    select_all(&mut w);
    assert_eq!((w.state().selection(), w.state().selected_guide_ids()), (&[ids[2], ids[1], ids[0]][..], &[guide][..]));
    let before = revision(&w);
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!((shape_ids(&w), guides(&w).len(), revision(&w)), (vec![], 0, before + 1), "one step for the page's four");
    undo(&mut w);
    assert_eq!((drawn(&w), guides(&w).len()), (ids.to_vec(), 1), "one Undo brings them all back");
    assert_eq!(w.state().ui_panics(), 0);
}

fn place_three(w: &mut Window) -> [u32; 3] {
    [put(w, 2.0, 2.0), put(w, 5.0, 4.0), put(w, 8.0, 6.0)]
}

#[test]
fn after_select_all_the_front_shape_stays_at_align_top() {
    let mut w = edit_window([1280.0, 900.0]);
    let [a, b, c] = place_three(&mut w);
    click_at(&mut w, 5.0, 4.0);
    assert_eq!(w.state().selection(), [b], "a click on B before Ctrl+A");
    select_all(&mut w);
    assert_eq!(w.state().selection(), [c, b, a], "front to back, whatever was clicked before");
    let before = bounds(&w, c);
    run_command(&mut w, "arrange.align", json!({"how": "top"}));
    assert_eq!(bounds(&w, c), before, "the front shape stays");
    assert!(near(bounds(&w, a).3, before.3, 1e-9), "A goes to C: {:?}", bounds(&w, a));
    assert!(near(bounds(&w, b).3, before.3, 1e-9), "B goes to C: {:?}", bounds(&w, b));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn after_send_to_back_c_select_all_align_top_leaves_the_front_b_staying() {
    let mut w = edit_window([1280.0, 900.0]);
    let [a, b, c] = place_three(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [c]}));
    run_command(&mut w, "arrange.order", json!({"to": "back"}));
    assert_eq!(drawn(&w), [c, a, b], "C is at the back and B in front");
    select_all(&mut w);
    assert_eq!(w.state().selection(), [b, a, c], "front to back");
    let before = bounds(&w, b);
    run_command(&mut w, "arrange.align", json!({"how": "top"}));
    assert_eq!(bounds(&w, b), before, "B, the front shape, stays");
    assert!(near(bounds(&w, a).3, before.3, 1e-9) && near(bounds(&w, c).3, before.3, 1e-9), "A and C go to B");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn copy_after_select_all_keeps_the_page_order_of_the_copies() {
    let mut w = edit_window([1280.0, 900.0]);
    let [a, b, c] = place_three(&mut w);
    select_all(&mut w);
    assert_eq!(w.state().selection(), [c, b, a]);
    run_command(&mut w, "clipboard.copy", json!({}));
    run_command(&mut w, "clipboard.paste", json!({}));
    w.rest();
    let ids = shape_ids(&w);
    assert_eq!(ids[..3], [a, b, c], "the originals stay in page order");
    let copies = &ids[3..];
    assert_eq!(copies.len(), 3, "{ids:?}");
    let xs: Vec<f64> = copies.iter().map(|id| bounds(&w, *id).0).collect();
    assert!(xs.windows(2).all(|pair| pair[0] < pair[1]), "the copies lie in page order, A's then B's then C's: {xs:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn group_after_select_all_keeps_the_page_order_of_the_members() {
    let mut w = edit_window([1280.0, 900.0]);
    let [a, b, c] = place_three(&mut w);
    select_all(&mut w);
    assert_eq!(w.state().selection(), [c, b, a]);
    run_command(&mut w, "arrange.group", json!({}));
    w.rest();
    let group = w.state().selection()[0];
    let doc = w.state().session().document().unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == group).unwrap();
    let members: Vec<u32> = shape.children.iter().map(|shape| shape.id).collect();
    assert_eq!(members, [a, b, c], "members keep the page order");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn bring_to_front_after_select_all_keeps_the_page_order() {
    let mut w = edit_window([1280.0, 900.0]);
    let [a, b, c] = place_three(&mut w);
    let locked = put(&mut w, 11.0, 9.0);
    run_command(&mut w, "layer.add", json!({"name": "Walls"}));
    run_command(&mut w, "layer.assign", json!({"ids": [locked], "layers": ["Walls"]}));
    run_command(&mut w, "layer.set", json!({"layer": "Walls", "lock": true}));
    select_all(&mut w);
    assert_eq!(w.state().selection(), [c, b, a], "the selectable shapes front to back");
    run_command(&mut w, "arrange.order", json!({"to": "front"}));
    assert_eq!(drawn(&w), [locked, a, b, c], "front keeps the page order among the moved shapes");
    run_command(&mut w, "arrange.order", json!({"to": "back"}));
    assert_eq!(drawn(&w), [a, b, c, locked], "back keeps it too");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn select_all_in_a_master_window_lists_front_to_back_and_aligns_to_the_front() {
    let mut w = edit_window([1280.0, 900.0]);
    let made = w.state_mut().execute("master.new", &json!({})).unwrap();
    w.rest();
    run_command(&mut w, "master.edit", json!({"master": made["id"].clone()}));
    for [x0, y0, x1, y1] in [[2.0, 2.0, 3.0, 3.0], [5.0, 4.0, 6.0, 5.0], [8.0, 6.0, 9.0, 7.0]] {
        w.state_mut().execute("shape.draw", &json!({"page": 1, "tool": "rectangle", "points": [[x0, y0], [x1, y1]]})).unwrap();
        w.rest();
    }
    let ids: Vec<u32> = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ids.len(), 3, "{ids:?}");
    key(&mut w, Key::A, Modifiers::COMMAND);
    assert_eq!(w.state().selection(), [ids[2], ids[1], ids[0]], "front to back in the window of a master");
    let before = bounds(&w, ids[2]);
    run_command(&mut w, "arrange.align", json!({"how": "top"}));
    assert_eq!(bounds(&w, ids[2]), before, "the front shape stays");
    assert!(near(bounds(&w, ids[0]).3, before.3, 1e-9) && near(bounds(&w, ids[1]).3, before.3, 1e-9), "the others go to it");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn guides_hidden_by_the_view_or_on_a_locked_or_hidden_layer_stay_out() {
    let mut w = edit_window([1280.0, 900.0]);
    let shape = put(&mut w, 2.0, 2.0);
    let guide = add_guide(&mut w, "vertical", 4.0);
    run_command(&mut w, "view.guides", json!({"on": false}));
    select_all(&mut w);
    assert_eq!((w.state().selection(), w.state().selected_guide_ids()), (&[shape][..], &[][..]), "Guides cleared on the View tab");
    run_command(&mut w, "view.guides", json!({"on": true}));
    run_command(&mut w, "layer.add", json!({"name": "Walls"}));
    run_command(&mut w, "layer.assign", json!({"ids": [guide], "layers": ["Walls"]}));
    for (change, taken) in [(json!({"lock": true}), false), (json!({"lock": false, "visible": false}), false), (json!({"visible": true}), true)] {
        let mut params = change.as_object().unwrap().clone();
        params.insert("layer".into(), json!("Walls"));
        run_command(&mut w, "layer.set", serde_json::Value::Object(params));
        key(&mut w, Key::Escape, Modifiers::NONE);
        select_all(&mut w);
        let want: &[u32] = if taken { &[guide] } else { &[] };
        assert_eq!(w.state().selected_guide_ids(), want, "{change}");
    }
}

#[test]
fn the_arrow_keys_move_the_shapes_and_guides_and_a_held_shape_once() {
    let mut w = edit_window([1280.0, 900.0]);
    let (held, guide) = rectangle_and_guide(&mut w);
    drag_with(&mut w, (7.0, 4.0), (4.8, 4.0), Modifiers::NONE);
    assert_eq!(held_to(&w, guide), vec![held], "the fixture: the shape is glued to the guide");
    let free = put(&mut w, 6.0, 2.0);
    let at = (bounds(&w, held), bounds(&w, free));
    select_all(&mut w);
    assert_eq!(w.state().selection().len(), 2);
    let before = revision(&w);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!((revision(&w), label(&w).as_deref()), (before + 1, Some("Move Objects")), "one step for both");
    assert!(near(guides(&w)[0].at, 4.03125, 1e-6), "{:?}", guides(&w));
    assert!(near(bounds(&w, held).0, at.0.0 + 0.03125, 1e-6), "the held shape goes once: {:?}", bounds(&w, held));
    assert!(near(bounds(&w, free).0, at.1.0 + 0.03125, 1e-6), "the free one goes the same way: {:?}", bounds(&w, free));
    assert_eq!(held_to(&w, guide), vec![held], "and stays held");
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    assert!(near(bounds(&w, held).1, at.0.1 + 0.03125, 1e-6) && near(bounds(&w, free).1, at.1.1 + 0.03125, 1e-6), "up, past an upright guide");
    assert!(near(guides(&w)[0].at, 4.03125, 1e-6), "which does not move up");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The shapes' places and fills after a group of commands on a page with two shapes, with or without two guides.
fn after_commands(with_guides: bool) -> Vec<PlaceAndFill> {
    let mut w = edit_window([1280.0, 900.0]);
    put(&mut w, 2.0, 3.0);
    put(&mut w, 5.0, 4.0);
    if with_guides {
        add_guide(&mut w, "vertical", 7.0);
        add_guide(&mut w, "horizontal", 8.0);
    }
    let guides_at: Vec<f64> = guides(&w).iter().map(|g| g.at).collect();
    select_all(&mut w);
    run_command(&mut w, "format.shape", json!({"fill": "#00FF00"}));
    run_command(&mut w, "arrange.rotate", json!({"by": 90}));
    run_command(&mut w, "arrange.group", json!({}));
    assert_eq!(guides(&w).iter().map(|g| g.at).collect::<Vec<_>>(), guides_at, "the guides are as they were");
    select_all(&mut w);
    run_command(&mut w, "clipboard.copy", json!({}));
    run_command(&mut w, "clipboard.paste", json!({}));
    w.rest();
    assert_eq!(guides(&w).len(), 2 * guides_at.len(), "the copy holds the guides too");
    assert_eq!(w.state().notice(), None, "and no command is refused");
    let doc = w.state().session().document().unwrap();
    let fill = |id: u32| {
        let group = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == id)?;
        group.children.iter().next().and_then(|m| m.sheet.cell("FillForegnd")).and_then(|c| c.value.as_ref()).map(|v| format!("{v:?}"))
    };
    drawn(&w).into_iter().map(|id| (bounds(&w, id), fill(id))).collect()
}

#[test]
fn format_rotate_group_and_copy_after_select_all_do_to_the_shapes_what_they_do_without_guides() {
    let (without, with) = (after_commands(false), after_commands(true));
    assert_eq!(without.len(), 2, "the group and its copy: {without:?}");
    assert_eq!(with, without);
}

#[test]
fn size_and_position_shows_no_boxes_while_shapes_and_guides_are_selected_together() {
    let mut w = edit_window([1280.0, 900.0]);
    put(&mut w, 2.0, 2.0);
    add_guide(&mut w, "vertical", 4.0);
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    select_all(&mut w);
    w.rest();
    assert!(w.query_by_label_contains("1 shape and 1 guide are selected").is_some());
    assert!(w.state().pane_field_text("pane.size.x").is_none_or(str::is_empty));
}

#[test]
fn a_drag_takes_the_guides_along_an_upright_one_across_only_and_a_level_one_up_and_down() {
    let mut w = edit_window([1280.0, 900.0]);
    let shape = put(&mut w, 3.0, 3.0);
    add_guide(&mut w, "vertical", 6.0);
    add_guide(&mut w, "horizontal", 7.0);
    let was = bounds(&w, shape);
    select_all(&mut w);
    let before = revision(&w);
    drag_with(&mut w, (3.0, 3.0), (4.0, 3.5), Modifiers::NONE);
    assert_eq!((revision(&w), label(&w).as_deref()), (before + 1, Some("Move Objects")), "one step");
    assert!(near(bounds(&w, shape).0, was.0 + 1.0, 1e-6) && near(bounds(&w, shape).1, was.1 + 0.5, 1e-6), "{:?}", bounds(&w, shape));
    let at: Vec<f64> = guides(&w).iter().map(|g| g.at).collect();
    assert!(near(at[0], 7.0, 1e-6) && near(at[1], 7.5, 1e-6), "{at:?}");
    assert_eq!(w.state().selected_guide_ids().len(), 2, "they stay selected");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drag_after_select_all_takes_a_held_shape_once_and_keeps_it_held() {
    let mut w = edit_window([1280.0, 900.0]);
    let (held, guide) = rectangle_and_guide(&mut w);
    drag_with(&mut w, (7.0, 4.0), (4.8, 4.0), Modifiers::NONE);
    assert_eq!(held_to(&w, guide), vec![held]);
    let free = put(&mut w, 6.0, 2.0);
    let at = (bounds(&w, held), bounds(&w, free));
    select_all(&mut w);
    drag_with(&mut w, (6.0, 2.0), (7.0, 2.0), Modifiers::NONE);
    assert!(near(guides(&w)[0].at, 5.0, 1e-6), "{:?}", guides(&w));
    assert!(near(bounds(&w, free).0, at.1.0 + 1.0, 1e-6), "free: {:?}", bounds(&w, free));
    assert!(near(bounds(&w, held).0, at.0.0 + 1.0, 1e-6), "held once: {:?}", bounds(&w, held));
    assert_eq!(held_to(&w, guide), vec![held]);
}

#[test]
fn a_drag_does_not_snap_back_to_a_guide_it_carries() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 7.0, 4.0);
    let shape = shape_ids(&w)[0];
    let guide = add_guide(&mut w, "vertical", 4.1);
    drag_with(&mut w, (7.0, 4.0), (4.87, 4.0), Modifiers::NONE);
    assert_eq!(held_to(&w, guide), vec![shape], "the fixture: the shape is glued to the guide, off the grid");
    select_all(&mut w);
    drag_with(&mut w, (4.85, 4.0), (4.94, 4.0), Modifiers::NONE);
    let left = bounds(&w, shape).0;
    assert!(!near(left, 4.1, 1e-3), "the guide it carries does not pull it back: {left}");
    assert!(near(guides(&w)[0].at, left, 1e-6), "and the guide goes with it: {:?}", guides(&w));
}

#[test]
fn a_drag_from_a_selected_guide_point_on_a_shape_moves_everything_selected() {
    let mut w = edit_window([1280.0, 900.0]);
    let shape = put(&mut w, 4.0, 5.0);
    let page = page_id(&w);
    w.state_mut().execute("guide.add", &json!({"page": page, "x": 4.0, "y": 5.0})).unwrap();
    w.rest();
    select_all(&mut w);
    let was = bounds(&w, shape).0;
    drag_with(&mut w, (4.0, 5.0), (6.0, 5.0), Modifiers::NONE);
    assert!(near(bounds(&w, shape).0, was + 2.0, 1e-6), "the shape moved: {:?}", bounds(&w, shape));
    let points = w.state_mut().execute("guide.list", &json!({"page": page})).unwrap()["points"].clone();
    assert!(near(points[0]["x"].as_f64().unwrap(), 6.0, 1e-6), "and the point with it: {points}");
}

#[test]
fn copy_and_paste_make_a_second_guide_beside_the_shapes_and_select_it_too() {
    let mut w = edit_window([1280.0, 900.0]);
    let shape = put(&mut w, 2.0, 3.0);
    add_guide(&mut w, "vertical", 6.0);
    let was = bounds(&w, shape).0;
    select_all(&mut w);
    run_command(&mut w, "clipboard.copy", json!({}));
    run_command(&mut w, "clipboard.paste", json!({}));
    w.rest();
    let shapes = drawn(&w);
    assert_eq!((shapes.len(), guides(&w).len()), (2, 2));
    let step = bounds(&w, shapes[1]).0 - was;
    assert!(step > 0.0 && near(guides(&w)[1].at, 6.0 + step, 1e-6), "by the same step as the shape: {step} {:?}", guides(&w));
    assert_eq!((w.state().selection().len(), w.state().selected_guide_ids().len()), (1, 1), "the copies are selected");
}

#[test]
fn cut_takes_the_guides_away_and_paste_brings_them_and_duplicate_copies_them() {
    let mut w = edit_window([1280.0, 900.0]);
    put(&mut w, 2.0, 3.0);
    add_guide(&mut w, "vertical", 6.0);
    select_all(&mut w);
    run_command(&mut w, "clipboard.cut", json!({}));
    w.rest();
    assert_eq!((drawn(&w).len(), guides(&w).len()), (0, 0), "both are cut");
    run_command(&mut w, "clipboard.paste", json!({}));
    w.rest();
    assert_eq!((drawn(&w).len(), guides(&w).len()), (1, 1));
    select_all(&mut w);
    run_command(&mut w, "clipboard.duplicate", json!({}));
    w.rest();
    assert_eq!((drawn(&w).len(), guides(&w).len()), (2, 2));
}

#[test]
fn guides_selected_alone_are_copied_and_pasted() {
    let mut w = edit_window([1280.0, 900.0]);
    put(&mut w, 2.0, 3.0);
    add_guide(&mut w, "vertical", 6.0);
    run_command(&mut w, "edit.selectByType", json!({"types": ["guide"]}));
    run_command(&mut w, "clipboard.copy", json!({}));
    run_command(&mut w, "clipboard.paste", json!({}));
    w.rest();
    assert_eq!((drawn(&w).len(), guides(&w).len()), (1, 2), "the guide alone");
}

#[test]
fn a_drag_with_ctrl_copies_the_guides_too() {
    let mut w = edit_window([1280.0, 900.0]);
    let shape = put(&mut w, 2.0, 3.0);
    add_guide(&mut w, "vertical", 6.0);
    let was = bounds(&w, shape);
    select_all(&mut w);
    drag_with(&mut w, (2.0, 3.0), (3.0, 5.0), Modifiers::COMMAND);
    assert_eq!((drawn(&w).len(), guides(&w).len()), (2, 2));
    assert_eq!(bounds(&w, shape), was, "the originals stay");
    assert!(near(guides(&w)[1].at, 7.0, 1e-6), "{:?}", guides(&w));
}

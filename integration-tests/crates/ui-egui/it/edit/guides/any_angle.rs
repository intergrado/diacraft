//! A guide that is neither level nor upright in the window: drawn across the view, selected by a click anywhere on its line, moved by a drag and by
//! the arrow keys, and pulling no shape. The pointer and the keys are given to egui as a person's would be. Lengths are paper inches.

use diacraft_engine::snap::{SlantedGuide, SnapPage};
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::guides::guides::{add_guide, element_center, held_to, near, page_id, press_and_drag, undo};
use crate::edit::text::editing::{at, click_at, drag_with, edit_window, key};
use crate::support::{Rest, Window, button, run_command};

fn slanted(w: &Window) -> SlantedGuide {
    let read = SnapPage::read(w.state().session().document().unwrap(), page_id(w)).unwrap();
    assert_eq!(read.slanted.len(), 1, "one guide along no axis: {:?}", read.slanted);
    read.slanted[0]
}

fn near_p(a: (f64, f64), b: (f64, f64), by: f64) -> bool {
    near(a.0, b.0, by) && near(a.1, b.1, by)
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn last(w: &Window) -> Option<&str> {
    w.state().session().history().and_then(|h| h.next_undo_label())
}

/// A window whose one guide goes through (4.25, 5) at 30 degrees, with nothing to pull but guides.
fn window_with_a_slanted_guide() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    let id = add_guide(&mut w, "horizontal", 5.0);
    let page = page_id(&w);
    run_command(&mut w, "guide.move", json!({"page": page, "id": id, "pin": {"x": 4.25}}));
    run_command(&mut w, "guide.move", json!({"page": page, "id": id, "angle": 30.0}));
    (w, id)
}

/// The point of that guide's line at `x`.
fn on_line(x: f64) -> (f64, f64) {
    (x, 5.0 + (x - 4.25) * 30.0_f64.to_radians().tan())
}

#[test]
fn a_click_anywhere_on_the_line_selects_the_guide_and_shows_no_handle() {
    let (mut w, id) = window_with_a_slanted_guide();
    w.state_mut().select(&[]);
    w.rest();
    let area = w.state().element("canvas").map(|e| e.rect);
    let drawn = w.state().element(&format!("canvas.slanted_guide.{id}")).expect("the guide is drawn").rect;
    assert!(area.is_none_or(|area| area.intersects(drawn)));
    let far = on_line(7.5);
    click_at(&mut w, far.0, far.1);
    assert_eq!(w.state().selected_guide_id(), Some(id), "far from its pin");
    assert!(w.state().selection().is_empty());
    assert!(w.state().element("canvas.handle.rotate").is_none(), "only its Angle turns it");
    // Beside the line a click takes nothing.
    click_at(&mut w, far.0, far.1 + 0.5);
    assert_eq!(w.state().selected_guide_id(), None);
}

#[test]
fn a_drag_by_the_line_puts_the_pin_where_it_is_let_go_and_keeps_the_angle() {
    let (mut w, id) = window_with_a_slanted_guide();
    let from = on_line(6.0);
    let to = (from.0, from.1 + 1.0);
    let before = steps(&w);
    let (start, end) = (at(&w, from.0, from.1), at(&w, to.0, to.1));
    press_and_drag(&mut w, start, end);
    let preview = w.state().drag_preview().expect("the drag has a landing");
    assert!(near_p(preview.guide_point.unwrap(), to, 2.0e-3), "{preview:?}");
    assert_eq!(steps(&w), before, "nothing is sent while the button is down");
    button(&mut w, end, false);
    w.rest();
    let g = slanted(&w);
    assert!(g.id == id && near_p(g.pin, to, 2.0e-3) && near(g.angle.to_degrees(), 30.0, 1.0e-9), "{g:?}");
    assert_eq!((steps(&w), last(&w)), (before + 1, Some("Move Objects")));
    undo(&mut w);
    assert!(near_p(slanted(&w).pin, (4.25, 5.0), 1.0e-9));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_arrow_key_moves_the_pin_by_the_step_of_the_zoom() {
    for (zoom, step) in
        [(1.0, 1.0 / 48.0), (2.0, 1.0 / 48.0), (0.5, 1.0 / 60.0), (0.75, 1.0 / 88.0), (1.5, 3.0 / 176.0), (3.0, 1.0 / 48.0), (4.0, 1.0 / 960.0)]
    {
        let (mut w, id) = window_with_a_slanted_guide();
        run_command(&mut w, "edit.selectByType", json!({"types": ["guide"]}));
        run_command(&mut w, "view.zoom", json!({"percent": zoom * 100.0}));
        assert_eq!(w.state().selected_guide_id(), Some(id));
        key(&mut w, Key::ArrowRight, Modifiers::NONE);
        let g = slanted(&w);
        assert!(near_p(g.pin, (4.25 + step, 5.0), 1.0e-6) && near(g.angle.to_degrees(), 30.0, 1.0e-9), "{zoom}: {g:?}");
        assert_eq!(last(&w), Some("Move Objects"), "{zoom}");
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
        assert!(near_p(slanted(&w).pin, (4.25 + step, 5.0 - step), 1.0e-6), "{zoom}: {:?}", slanted(&w));
    }
}

#[test]
fn a_shape_held_while_the_guide_was_level_goes_along_with_a_drag_of_the_turned_guide() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    let guide = add_guide(&mut w, "horizontal", 5.0);
    let page = page_id(&w);
    let made = w.state_mut().execute("shape.drop", &json!({"page": page, "master": "rectangle", "x": 5.0, "y": 5.02, "snap": true})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    assert_eq!(held_to(&w, guide), vec![id]);
    run_command(&mut w, "guide.move", json!({"page": page, "id": guide, "angle": 30.0}));
    // The guide's pin is at (0, 5). It is taken hold of left of the rectangle, where the window shows its line.
    let from = (2.0, 5.0 + 2.0 * 30.0_f64.to_radians().tan());
    let was = middle(&w, id);
    drag_with(&mut w, from, (from.0, from.1 - 1.0), Modifiers::NONE);
    assert_eq!(held_to(&w, guide), vec![id], "still held");
    let g = slanted(&w);
    let (now, dir) = (middle(&w, id), (g.angle.cos(), g.angle.sin()));
    let off = (now.0 - g.at.0) * dir.1 - (now.1 - g.at.1) * dir.0;
    assert!(near(off, 0.0, 1.0e-6), "its middle is on the line: {now:?} {g:?}");
    assert!(now.1 < was.1 - 0.1, "it went along: {was:?} {now:?}");
}

/// The middle of a shape's box on the page.
fn middle(w: &Window, id: u32) -> (f64, f64) {
    let (x0, y0, x1, y1) = crate::edit::guides::guides::bounds(w, id);
    ((x0 + x1) / 2.0, (y0 + y1) / 2.0)
}

#[test]
fn a_dragged_shape_is_not_pulled_to_a_slanted_guide() {
    let (mut w, guide) = window_with_a_slanted_guide();
    let page = page_id(&w);
    let made = w.state_mut().execute("shape.drop", &json!({"page": page, "master": "rectangle", "x": 7.0, "y": 3.0})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    w.rest();
    let to = (6.0, on_line(6.0).1 + 0.04);
    drag_with(&mut w, (7.0, 3.0), to, Modifiers::NONE);
    assert!(near_p(middle(&w, id), to, 2.0e-3), "it stands where it was let go: {:?}", middle(&w, id));
    assert!(held_to(&w, guide).is_empty());
}

#[test]
fn delete_takes_a_slanted_guide_away_and_select_by_type_finds_it() {
    let (mut w, id) = window_with_a_slanted_guide();
    run_command(&mut w, "edit.selectByType", json!({"types": ["guide"]}));
    assert_eq!(w.state().selected_guide_id(), Some(id));
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(last(&w), Some("Delete"));
    assert!(w.state().element(&format!("canvas.slanted_guide.{id}")).is_none());
    undo(&mut w);
    assert_eq!(slanted(&w).id, id);
    let _middle = element_center(&w, &format!("canvas.slanted_guide.{id}"));
}

/// A rectangle dropped at (3, 3) beside the guide, and both taken by Select All.
fn a_shape_and_the_guide_selected() -> (Window, u32, u32) {
    let (mut w, guide) = window_with_a_slanted_guide();
    let page = page_id(&w);
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 3.0, "y": 3.0})).unwrap();
    w.rest();
    let shape = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    key(&mut w, Key::A, Modifiers::COMMAND);
    assert_eq!(
        (w.state().selection(), w.state().selected_guide_ids()),
        (&[shape][..], &[guide][..]),
        "Select All takes the guide a click could select"
    );
    (w, shape, guide)
}

#[test]
fn a_drag_and_an_arrow_key_take_a_slanted_guide_along_with_the_shapes_selected() {
    let (mut w, shape, _) = a_shape_and_the_guide_selected();
    let (was, before) = (middle(&w, shape), steps(&w));
    let (from, to) = (at(&w, 3.0, 3.0), at(&w, 4.0, 3.5));
    press_and_drag(&mut w, from, to);
    assert_eq!(steps(&w), before, "nothing is sent while the button is down");
    button(&mut w, to, false);
    w.rest();
    let gone = (middle(&w, shape).0 - was.0, middle(&w, shape).1 - was.1);
    assert!(near_p(gone, (1.0, 0.5), 2.0e-3), "the shape: {gone:?}");
    assert!(near_p(slanted(&w).pin, (4.25 + gone.0, 5.0 + gone.1), 1.0e-6), "the guide goes both ways with it: {:?}", slanted(&w));
    assert_eq!((steps(&w), last(&w)), (before + 1, Some("Move Objects")));
    let (pin, was) = (slanted(&w).pin, middle(&w, shape));
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    let up = middle(&w, shape).1 - was.1;
    assert!(up > 0.0 && near_p(slanted(&w).pin, (pin.0, pin.1 + up), 1.0e-6), "one key moves both by one step: {up} {:?}", slanted(&w));
    assert_eq!(steps(&w), before + 2);
    assert_eq!(w.state().ui_panics(), 0);
}

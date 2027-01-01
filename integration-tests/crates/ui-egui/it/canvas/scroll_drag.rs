//! A drag held near an edge of the drawing area scrolls the view toward it, by the window's clock, and what is dragged stays under the pointer.

use std::time::Duration;

use diacraft_testkit::fixtures::landscape_session;
use egui::{Key, Modifiers, Pos2, pos2, vec2};
use serde_json::json;

use super::scroll_bars::{letter, near, rect, seen};
use crate::canvas::touch::{Hand, settle};
use crate::edit::text::editing::{at, key_without_waiting};
use crate::support::{Rest, Window, button, move_to, run_command};

/// Where a rectangle stands on the page, and the rectangle itself.
fn drop_at(w: &mut Window, x: f64, y: f64) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap();
    w.state_mut().select(&[]);
    w.rest();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn cell(w: &Window, id: u32, name: &str) -> f64 {
    let shapes = &w.state().session().document().unwrap().pages.get(0).unwrap().shapes;
    let shape = shapes.iter().find(|shape| shape.id == id).expect("the shape");
    shape.sheet.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap()
}

/// The width of a shape whose width its master may hold.
fn width_of(w: &mut Window, id: u32) -> f64 {
    let placement = w.state_mut().execute("shape.placement", &json!({"ids": [id], "page": 1})).unwrap();
    placement["shapes"][0]["width"].as_f64().unwrap()
}

fn undo_len(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// Presses at `from` and holds the button with the pointer at `to`.
fn take(w: &mut Window, from: Pos2, to: Pos2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    move_to(w, from + (to - from) * 0.3);
    move_to(w, to);
}

fn let_go(w: &mut Window, to: Pos2) {
    button(w, to, false);
    w.rest();
}

/// `millis` of the window's time pass, a frame every 100 ms.
fn hold(w: &mut Window, millis: u64) {
    for _ in 0..millis / 100 {
        w.advance(Duration::from_millis(100));
        w.step();
    }
}

/// A point `inset` points inside the right edge of the drawing area, at the height of `level`.
fn inside_right(w: &Window, inset: f32, level: f32) -> Pos2 {
    pos2(rect(w, "canvas").right() - inset, level)
}

/// A rectangle held 5 points inside the right edge for 2.3 seconds: the view is 320 points farther, the rectangle is still under the pointer, and one Undo gives back its place.
#[test]
fn a_shape_held_near_the_right_edge_scrolls_the_view_and_stays_under_the_pointer() {
    let mut w = letter();
    let id = drop_at(&mut w, 4.0, 5.0);
    let (from, was, steps) = (at(&w, 4.0, 5.0), seen(&w), undo_len(&w));
    let to = inside_right(&w, 5.0, from.y);
    take(&mut w, from, to);
    near(seen(&w).left, was.left, "not at once");
    hold(&mut w, 2300);
    near(seen(&w).left, was.left + 320.0 / 96.0, "160 points a second after 0.3 seconds");
    let under = w.state().page_point_at(to).unwrap();
    let delta = w.state().drag_preview().expect("the move").delta.expect("a delta");
    assert!((4.0 + delta.0 - under.0).abs() < 0.2, "the rectangle is under the pointer: {delta:?} {under:?}");
    let_go(&mut w, to);
    assert!((cell(&w, id, "PinX") - under.0).abs() < 0.2, "it landed where the view is now: {} {under:?}", cell(&w, id, "PinX"));
    assert_eq!(undo_len(&w), steps + 1, "one step");
    near(seen(&w).left, was.left + 320.0 / 96.0, "letting go keeps the view");
    w.state_mut().execute("edit.undo", &json!({})).unwrap();
    assert!((cell(&w, id, "PinX") - 4.0).abs() < 1e-6, "the place is back");
}

/// A guide pulled out of a ruler asks for no frames of its own: a pointer that rests in the zone brings no events, so the window asks for the frames in which the view moves.
#[test]
fn a_guide_held_at_the_edge_scrolls_in_frames_that_the_window_asks_for() {
    let mut w = letter();
    let (ruler, was) = (rect(&w, "canvas.ruler.left"), seen(&w));
    let from = ruler.center();
    let to = inside_right(&w, 5.0, from.y);
    take(&mut w, from, to);
    for _ in 0..6 {
        w.advance(Duration::from_millis(100));
        w.step();
        let waits = w.output().viewport_output.values().map(|viewport| viewport.repaint_delay).min().unwrap();
        assert!(waits <= Duration::from_millis(300), "the window comes back by itself: {waits:?}");
    }
    assert!(seen(&w).left > was.left + 0.3, "{:?} {was:?}", seen(&w));
    let_go(&mut w, to);
}

#[test]
fn a_rest_of_a_fifth_of_a_second_scrolls_nothing() {
    let mut w = letter();
    drop_at(&mut w, 4.0, 5.0);
    let (from, was) = (at(&w, 4.0, 5.0), seen(&w));
    let to = inside_right(&w, 5.0, from.y);
    take(&mut w, from, to);
    hold(&mut w, 200);
    near(seen(&w).left, was.left, "0.2 s");
    let_go(&mut w, to);
}

#[test]
fn a_drag_held_outside_the_edge_scrolls_nothing() {
    let mut w = letter();
    drop_at(&mut w, 4.0, 5.0);
    let (from, was) = (at(&w, 4.0, 5.0), seen(&w));
    let to = inside_right(&w, -5.0, from.y);
    take(&mut w, from, to);
    hold(&mut w, 2000);
    near(seen(&w).left, was.left, "outside");
    let_go(&mut w, to);
}

#[test]
fn a_drag_that_begins_in_the_zone_waits_until_it_has_left_it() {
    let mut w = letter();
    drop_at(&mut w, 4.0, 5.0);
    let shift = inside_right(&w, 8.0, 0.0).x - at(&w, 4.0, 5.0).x;
    run_command(&mut w, "view.pan", json!({"dx": shift, "dy": 0}));
    let (from, was) = (at(&w, 4.0, 5.0), seen(&w));
    let below = from + vec2(0.0, 40.0);
    take(&mut w, from, below);
    hold(&mut w, 1000);
    near(seen(&w).left, was.left, "it began in the zone");
    let middle = rect(&w, "canvas").center();
    move_to(&mut w, middle);
    move_to(&mut w, below);
    hold(&mut w, 1000);
    assert!(seen(&w).left > was.left + 0.5, "after it left the zone it scrolls: {:?} {was:?}", seen(&w));
    let_go(&mut w, below);
}

#[test]
fn a_corner_scrolls_both_ways() {
    let mut w = letter();
    drop_at(&mut w, 4.0, 5.0);
    let (from, was) = (at(&w, 4.0, 5.0), seen(&w));
    let corner = rect(&w, "canvas").right_bottom() - vec2(5.0, 5.0);
    take(&mut w, from, corner);
    hold(&mut w, 1300);
    let now = seen(&w);
    near(now.left, was.left + 160.0 / 96.0, "right");
    near(now.bottom, was.bottom - 160.0 / 96.0, "down");
    let_go(&mut w, corner);
}

#[test]
fn escape_puts_the_view_back_and_the_shape_stays() {
    let mut w = letter();
    let id = drop_at(&mut w, 4.0, 5.0);
    let (from, was, steps) = (at(&w, 4.0, 5.0), seen(&w), undo_len(&w));
    let to = inside_right(&w, 5.0, from.y);
    take(&mut w, from, to);
    hold(&mut w, 1300);
    assert!(seen(&w).left > was.left + 1.0, "it scrolled");
    key_without_waiting(&mut w, Key::Escape, Modifiers::NONE);
    near(seen(&w).left, was.left, "back");
    near(seen(&w).bottom, was.bottom, "back");
    hold(&mut w, 600);
    near(seen(&w).left, was.left, "and it stays");
    let_go(&mut w, to);
    assert!((cell(&w, id, "PinX") - 4.0).abs() < 1e-6 && undo_len(&w) == steps, "nothing was moved");
}

#[test]
fn a_selection_net_held_at_the_left_edge_takes_in_what_comes_into_view() {
    let mut w = letter();
    let left = seen(&w).left;
    let far = drop_at(&mut w, left - 1.0, 4.5);
    // Both corners of the net are in view: the page from 2.6 to 8.4 in up shows.
    let (from, was) = (at(&w, 4.0, 4.0), seen(&w));
    let to = pos2(rect(&w, "canvas").left() + 5.0, at(&w, 4.0, 5.0).y);
    take(&mut w, from, to);
    hold(&mut w, 1800);
    assert!(seen(&w).left < was.left - 2.0, "{:?} {was:?}", seen(&w));
    let_go(&mut w, to);
    assert!(w.state().selection().contains(&far), "the net reached the shape beside: {:?}", w.state().selection());
}

#[test]
fn a_shape_being_drawn_held_at_the_bottom_edge_grows_beyond_what_was_in_view() {
    let mut w = letter();
    run_command(&mut w, "tool.rectangle", json!({}));
    let (from, was) = (at(&w, 2.0, 5.0), seen(&w));
    let to = pos2(at(&w, 5.0, 5.0).x, rect(&w, "canvas").bottom() - 5.0);
    take(&mut w, from, to);
    hold(&mut w, 1300);
    assert!(seen(&w).bottom < was.bottom - 1.0, "{:?} {was:?}", seen(&w));
    let_go(&mut w, to);
    let id = w.state().selection()[0];
    let low = cell(&w, id, "PinY") - cell(&w, id, "Height") / 2.0;
    assert!(low < was.bottom - 0.8, "it reaches where the view went: {low} {was:?}");
}

#[test]
fn a_handle_held_at_the_right_edge_makes_the_shape_wider_than_the_pointer_went() {
    let mut w = letter();
    let id = drop_at(&mut w, 3.0, 5.0);
    w.state_mut().select(&[id]);
    w.rest();
    let width = width_of(&mut w, id);
    let from = at(&w, 3.0 + width / 2.0, 5.0);
    let to = inside_right(&w, 5.0, from.y);
    take(&mut w, from, to);
    hold(&mut w, 1800);
    let_go(&mut w, to);
    let by_the_pointer = f64::from(to.x - from.x) / 96.0;
    let now = width_of(&mut w, id);
    assert!(now > width + by_the_pointer + 1.5, "{now} {width} {by_the_pointer}");
}

#[test]
fn the_end_of_a_drawn_line_held_at_the_right_edge_scrolls_and_the_line_grows() {
    let mut w = letter();
    let made = w.state_mut().execute("shape.draw", &json!({"page": 1, "tool": "line", "points": [[1.5, 5.0], [3.0, 5.0]]})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    w.state_mut().select(&[id]);
    w.rest();
    let end = cell(&w, id, "EndX");
    let from = at(&w, end, 5.0);
    let to = inside_right(&w, 5.0, from.y);
    take(&mut w, from, to);
    hold(&mut w, 1800);
    let_go(&mut w, to);
    let by_the_pointer = f64::from(to.x - from.x) / 96.0;
    let now = cell(&w, id, "EndX");
    assert!(now > end + by_the_pointer + 1.5, "{now} {end} {by_the_pointer}");
}

#[test]
fn a_master_carried_across_the_left_edge_without_a_stop_scrolls_nothing() {
    let mut w = letter();
    let was = seen(&w);
    let tile = rect(&w, "shapes.tile.Rectangle").center();
    let to = at(&w, 4.0, 5.0);
    take(&mut w, tile, to);
    near(seen(&w).left, was.left, "carried across");
    let_go(&mut w, to);
    near(seen(&w).left, was.left, "and dropped");
}

#[test]
fn a_master_held_at_the_left_edge_scrolls_and_lands_where_the_view_is() {
    let mut w = letter();
    // With no snap the drop is where the pointer is, to a hair.
    run_command(&mut w, "snap.set", json!({"snap": false}));
    let was = seen(&w);
    let tile = rect(&w, "shapes.tile.Rectangle").center();
    let to = pos2(rect(&w, "canvas").left() + 5.0, at(&w, 4.0, 5.0).y);
    take(&mut w, tile, to);
    hold(&mut w, 1300);
    near(seen(&w).left, was.left - 160.0 / 96.0, "left");
    let under = w.state().page_point_at(to).unwrap();
    let_go(&mut w, to);
    let id = w.state().selection()[0];
    assert!((cell(&w, id, "PinX") - under.0).abs() < 0.02, "{} {under:?}", cell(&w, id, "PinX"));
}

#[test]
fn the_view_goes_no_farther_than_the_bars() {
    let mut w = letter();
    drop_at(&mut w, 4.0, 5.0);
    let from = at(&w, 4.0, 5.0);
    let to = inside_right(&w, 5.0, from.y);
    take(&mut w, from, to);
    for _ in 0..60 {
        w.advance(Duration::from_millis(500));
        w.step();
    }
    near(seen(&w).right, 17.0, "the right end of the range");
    let_go(&mut w, to);
}

/// The edge is that of the window's own drawing area: of two windows side by side, the left edge of the one in front is in the middle of the program window.
#[test]
fn a_window_side_by_side_scrolls_at_its_own_edge() {
    let mut w = letter();
    w.state_mut().open_beside(landscape_session()).unwrap();
    w.rest();
    run_command(&mut w, "window.arrangeAll", json!({}));
    drop_at(&mut w, 4.0, 4.0);
    let canvas = rect(&w, "canvas");
    assert!(canvas.left() > 300.0, "the window in front is the right one: {canvas:?}");
    let (from, was) = (at(&w, 4.0, 4.0), seen(&w));
    let to = pos2(canvas.left() + 5.0, from.y);
    take(&mut w, from, to);
    hold(&mut w, 1300);
    assert!(seen(&w).left < was.left - 1.0, "{:?} {was:?}", seen(&w));
    let_go(&mut w, to);
}

#[test]
fn a_finger_that_drags_a_shape_to_an_edge_scrolls_too() {
    let mut w = letter();
    let id = drop_at(&mut w, 4.0, 5.0);
    w.state_mut().select(&[id]);
    w.rest();
    let (from, was) = (at(&w, 4.0, 5.0), seen(&w));
    let mut hand = Hand::new();
    hand.down(&mut w, 1, from);
    w.step();
    let to = inside_right(&w, 5.0, from.y);
    for step in 1..=5 {
        hand.to(&mut w, 1, from + (to - from) * (step as f32 / 5.0));
        w.step();
    }
    hold(&mut w, 1300);
    assert!(seen(&w).left > was.left + 1.0, "{:?} {was:?}", seen(&w));
    hand.up(&mut w, 1, to);
    settle(&mut w);
}

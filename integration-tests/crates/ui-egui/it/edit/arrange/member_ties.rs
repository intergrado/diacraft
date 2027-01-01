//! A member of a group that is dragged, moved by the arrow keys or sized by a handle in the window goes on following its group: what the pointer and the keys do
//! writes the shares of the group's size again, and a number typed in Size & Position stands.

use diacraft_engine::draw::shape_corners;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::draw::lock_ghost::{execute, press_and_move, release, select, window};
use crate::edit::text::editing::{at, drag_with, key};
use crate::support::Window;

/// A group 4 by 3 inches with its lower left corner at (2, 3): a rectangle of that size, and a rectangle 1 by 1 at (3, 4) inside it. → the group and the small one, which is selected.
fn small_in_large() -> (Window, u32, u32) {
    let mut w = window();
    let mut drawn = |from: [f64; 2], to: [f64; 2]| {
        let answer = execute(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [from, to]}));
        u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
    };
    let (large, small) = (drawn([2.0, 3.0], [6.0, 6.0]), drawn([3.0, 4.0], [4.0, 5.0]));
    let answer = execute(&mut w, "shape.group", json!({"ids": [large, small], "page": 1}));
    let g = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    select(&mut w, &[small]);
    (w, g, small)
}

/// The box of the shape `id` on the page (lower left, then size), a member's too, whose own cells are in its group's coordinates.
fn box_on_page(w: &Window, id: u32) -> (f64, f64, f64, f64) {
    let corners = shape_corners(w.state().session().document().unwrap(), 1, id).unwrap();
    let least = |of: fn(&(f64, f64)) -> f64| corners.iter().map(of).fold(f64::INFINITY, f64::min);
    let most = |of: fn(&(f64, f64)) -> f64| corners.iter().map(of).fold(f64::NEG_INFINITY, f64::max);
    let (left, bottom) = (least(|p| p.0), least(|p| p.1));
    (left, bottom, most(|p| p.0) - left, most(|p| p.1) - bottom)
}

/// Checks that the box of the member `id` is `want` on the page (lower left, then size), that the group's is the one it was, and that the group made twice as wide by its cell
/// takes the member along: `wide`, from the group's lower left corner.
#[track_caller]
fn follows(w: &mut Window, (g, id): (u32, u32), want: (f64, f64, f64, f64), wide: (f64, f64, f64, f64)) {
    near(box_on_page(w, id), want);
    near(box_on_page(w, g), (2.0, 3.0, 4.0, 3.0));
    execute(w, "sheet.set_cell", json!({"page": 1, "id": g, "cell": "Width", "formula": "8 in"}));
    let (left, bottom, ..) = box_on_page(w, g);
    let (x, y, width, height) = box_on_page(w, id);
    near((x - left, y - bottom, width, height), wide);
    assert_eq!(w.state().ui_panics(), 0);
}

/// To a hundredth of an inch: the pointer is on a whole point of the screen.
#[track_caller]
fn near(got: (f64, f64, f64, f64), want: (f64, f64, f64, f64)) {
    let off = [got.0 - want.0, got.1 - want.1, got.2 - want.2, got.3 - want.3];
    assert!(off.iter().all(|d| d.abs() < 1.0e-2), "{got:?} is not {want:?}");
}

#[test]
fn a_member_dragged_with_the_pointer_follows_its_group_afterwards() {
    let (mut w, g, b) = small_in_large();
    drag_with(&mut w, (3.5, 4.5), (4.0, 4.5), Modifiers::ALT);
    follows(&mut w, (g, b), (3.5, 4.0, 1.0, 1.0), (3.0, 1.0, 2.0, 1.0));
}

#[test]
fn a_member_moved_by_ten_presses_of_an_arrow_key_follows_its_group_afterwards() {
    let (mut w, g, b) = small_in_large();
    for _ in 0..10 {
        key(&mut w, Key::ArrowRight, Modifiers::NONE);
    }
    let gone = box_on_page(&w, b).0 - 3.0;
    assert!(gone > 0.1 && gone < 1.9, "ten ticks of the ruler, inside the group: {gone}");
    follows(&mut w, (g, b), (3.0 + gone, 4.0, 1.0, 1.0), ((1.0 + gone) * 2.0, 1.0, 2.0, 1.0));
}

#[test]
fn a_member_sized_by_its_right_handle_follows_its_group_afterwards() {
    let (mut w, g, b) = small_in_large();
    let (from, to) = (at(&w, 4.0, 4.5), at(&w, 4.5, 4.5));
    press_and_move(&mut w, from, to);
    release(&mut w, to);
    follows(&mut w, (g, b), (3.0, 4.0, 1.5, 1.0), (2.0, 1.0, 3.0, 1.0));
}

#[test]
fn a_member_whose_width_is_typed_keeps_it_and_its_place_follows_its_group_afterwards() {
    let (mut w, g, b) = small_in_large();
    // What the Width field of Size & Position sends.
    execute(&mut w, "shape.size", json!({"page": 1, "ids": [b], "width": 0.75}));
    // Its middle is at 1.5 of 4 along, and at 3 of 8 afterwards.
    follows(&mut w, (g, b), (3.125, 4.0, 0.75, 1.0), (2.625, 1.0, 0.75, 1.0));
}

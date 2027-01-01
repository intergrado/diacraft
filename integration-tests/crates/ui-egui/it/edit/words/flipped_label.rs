//! The pointer on the words of a flipped icon whose name stands below it: the block is mirrored whole with the shape, so a click on the words selects it where they are now and finds nothing
//! where they were, and the yellow label handle sits on the block.

use diacraft_engine::draw::{shape_corners, text_block_place};
use egui::Rect;
use serde_json::json;

use crate::edit::text::editing::{at, click_at, edit_window};
use crate::support::{Rest, Window};

/// The middle of the block of words of shape `id`, in inches on the page.
fn words_of(w: &Window, id: u32) -> (f64, f64) {
    let corners = text_block_place(w.state().session().document().unwrap(), 1, id).expect("a block").corners;
    corners.iter().fold((0.0, 0.0), |(x, y), corner| (x + corner.0 / 4.0, y + corner.1 / 4.0))
}

/// The lowest and the highest point of the box of shape `id`, in inches on the page.
fn heights_of(w: &Window, id: u32) -> (f64, f64) {
    let corners = shape_corners(w.state().session().document().unwrap(), 1, id).expect("a box");
    corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), corner| (low.min(corner.1), high.max(corner.1)))
}

#[test]
fn a_click_on_the_words_of_a_flipped_icon_selects_it_where_they_are_and_nothing_where_they_were() {
    let mut w = edit_window([1400.0, 900.0]);
    let id = w.state_mut().execute("shape.drop", &json!({"master": "cloud-compute.compute", "page": 1, "x": 5.0, "y": 4.0})).unwrap()["id"]
        .as_u64()
        .unwrap() as u32;
    w.rest();
    let (below, (low, high)) = (words_of(&w, id), heights_of(&w, id));
    assert!(below.1 < low, "the name stands under the icon: {below:?} against {low}");

    w.state_mut().execute("shape.flip", &json!({"ids": [id], "axis": "vertical"})).unwrap();
    w.state_mut().select(&[]);
    w.rest();
    let above = words_of(&w, id);
    assert!(above.1 > high, "and above it once flipped: {above:?} against {high}");

    click_at(&mut w, below.0, below.1);
    assert!(w.state().selection().is_empty(), "nothing is where the words were: {:?}", w.state().selection());
    click_at(&mut w, above.0, above.1);
    assert_eq!(w.state().selection(), [id], "the words select their shape");

    let corners = text_block_place(w.state().session().document().unwrap(), 1, id).expect("a block").corners;
    let block = Rect::from_points(&corners.map(|corner| at(&w, corner.0, corner.1)));
    let handle = w.state().control_handle_point(id, 0).expect("the label handle shows");
    assert!(block.expand(1.0).contains(handle), "the handle sits on the block: {handle:?} against {block:?}");
}

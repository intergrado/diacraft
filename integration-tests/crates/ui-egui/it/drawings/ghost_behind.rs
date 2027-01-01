//! The ghost of a master dragged over the tile of a window behind is the shape that the drop makes there: where that window's page has other units than the page on view, it takes the
//! proportions of those units.

use egui::Pos2;
use serde_json::json;

use super::side_by_side::tile;
use super::strip::beside;
use crate::edit::text::editing::at;
use crate::support::{Window, button, drawing_window, move_to, run_command};

const SIZE: [f32; 2] = [1200.0, 800.0];

/// The height of the ghost as a share of its width.
fn height_to_width(w: &Window) -> f32 {
    let ghost = w.state().tile_ghost_rect().expect("the ghost is drawn");
    ghost.height() / ghost.width()
}

/// Carries the held pointer from `from` to `to`.
fn carry(w: &mut Window, from: Pos2, to: Pos2) {
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
}

/// The drawing in front is metric and the one behind it is US: the Title of a title block is 40 by 7.5 mm in the first and 1.5 by 0.375 in in the second.
#[test]
fn the_ghost_has_the_proportions_of_the_page_it_is_held_over() {
    let mut w = drawing_window(SIZE);
    beside(&mut w);
    run_command(&mut w, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    run_command(&mut w, "stencil.open", json!({"id": "title-blocks"}));
    assert!(w.state_mut().show_stencil("title-blocks"));
    // The Title stands far down the gallery: the box of the Shapes window brings it into view.
    run_command(&mut w, "window.shapeFilter", json!({"query": "Title"}));
    run_command(&mut w, "window.arrangeAll", json!({}));
    let from = w.state().element("shapes.tile.Title").expect("the tile is drawn").rect.center();
    let own = at(&w, 5.0, 4.0);
    let other = tile(&w, 1).center();
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    let (metric, us) = (7.5 / 40.0, 0.375 / 1.5);
    carry(&mut w, from, own);
    assert!((height_to_width(&w) - metric).abs() < 0.02, "over its own page: {}", height_to_width(&w));
    carry(&mut w, own, other);
    assert!((height_to_width(&w) - us).abs() < 0.02, "over the US page behind: {}", height_to_width(&w));
    carry(&mut w, other, own);
    assert!((height_to_width(&w) - metric).abs() < 0.02, "back over its own page: {}", height_to_width(&w));
    button(&mut w, own, false);
    assert_eq!(w.state().ui_panics(), 0);
}

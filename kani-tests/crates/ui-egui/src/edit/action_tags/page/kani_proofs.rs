//! Kani harness of the room between a button and the paper it belongs to. `Rect::clamp` ends the program for a rectangle whose left is right of its right or is no number: `paper_of` makes the paper of
//! two corners in any order, neither of which is no number while the page has a size.

use egui::pos2;

use super::*;

/// A place within 10^30 points of the window's corner.
fn any_place() -> egui::Pos2 {
    let (x, y): (f32, f32) = (kani::any(), kani::any());
    kani::assume(x.abs() <= 1.0e30 && y.abs() <= 1.0e30);
    pos2(x, y)
}

/// [`between`], for **every** paper made of two corners and every button: no panic, and the room holds the button and a place of the paper.
#[kani::proof]
fn the_room_between_a_button_and_its_paper_holds_the_button_and_a_place_of_the_paper() {
    let paper = Rect::from_two_pos(any_place(), any_place());
    let button = Rect::from_two_pos(any_place(), any_place());
    let room = between(paper, button);
    assert!(room.min.x <= button.min.x && room.max.x >= button.max.x && room.min.y <= button.min.y && room.max.y >= button.max.y);
    assert!(room.min.x <= paper.max.x && room.max.x >= paper.min.x && room.min.y <= paper.max.y && room.max.y >= paper.min.y);
    kani::cover!((button.min.x > paper.max.x) & (paper.max.x > 100.0), "a button right of its paper");
}

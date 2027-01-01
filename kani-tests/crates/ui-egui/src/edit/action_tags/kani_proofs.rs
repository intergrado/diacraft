//! The button of an action tag that the keyboard asked for, moved into the drawing area (`within`).
//!
//! **Whose numbers these are.** `tag_buttons` hands over the drawing area, which `canvas::part_beside` makes of what egui leaves the drawing, and a button of finite numbers. Both `clamp`s
//! end the program for an area whose left or upper edge is no number, and for no other: egui gives none.
use super::*;

/// Farther than any place on a screen, in points.
const FARTHEST: f32 = 65_536.0;

/// `within` for **any** area on the screen, one narrower or lower than the button and one turned inside out included, and a button **anywhere**, at no number too: no panic, and the button,
/// 20 points square, begins in the area and ends in it (within five thousandths of a point) where the area has room for it. In a smaller one it begins at the area's corner.
#[kani::proof]
fn a_button_asked_for_by_a_key_lies_in_the_drawing_area() {
    let area = Rect::from_min_max(egui::pos2(kani::any(), kani::any()), egui::pos2(kani::any(), kani::any()));
    let on_the_screen = |v: f32| (-FARTHEST <= v) & (v <= FARTHEST);
    kani::assume(on_the_screen(area.min.x) & on_the_screen(area.min.y) & on_the_screen(area.max.x) & on_the_screen(area.max.y));
    let at = egui::pos2(kani::any(), kani::any());
    kani::assume(!at.x.is_nan() & !at.y.is_nan());
    let found = within(area, Rect::from_min_max(at, at));
    // A place left of the screen's first 20 points is a sum that is rounded.
    let hair = 0.005;
    assert!((found.left() >= area.left()) & (found.top() >= area.top()));
    assert!((area.width() < SIDE) | (found.right() <= area.right() + hair));
    assert!((area.height() < SIDE) | (found.bottom() <= area.bottom() + hair));
    assert!((area.width() >= SIDE) | (found.left() <= area.left() + hair));
    kani::cover!((area.width() < 20.0) & (found.left() == area.left()), "an area narrower than the button");
    kani::cover!((at.x == f32::INFINITY) & (found.right() == area.right()), "a button far to the right");
    kani::cover!((found.min == at) & (area.width() > 100.0), "a button in view");
}

//! The box drawn in the picture of Pan & Zoom (`drawn_box`).
//!
//! That the box holds the point the pointer is at, to a hundredth of a point, is held by `a_box_drawn_reaches_the_pointer` of the unit tests: it follows from a product and its quotient,
//! which do not finish here.
use super::*;

/// `drawn_box` in **any** drawing area of 16 points or more each way less a hair (`canvas::part_beside` makes none smaller) up to 65,536, from any press to any pointer as far as that: a box
/// of finite numbers, cornered at the press, on the side of it that the pointer is on.
#[kani::proof]
fn a_box_drawn_is_cornered_at_the_press() {
    const FARTHEST: f32 = 65_536.0;
    let place = || {
        let at: f32 = kani::any();
        kani::assume((-FARTHEST <= at) & (at <= FARTHEST));
        at
    };
    let size = vec2(kani::any(), kani::any());
    kani::assume((15.99 <= size.x) & (size.x <= FARTHEST) & (15.99 <= size.y) & (size.y <= FARTHEST));
    let area = Rect::from_min_max(pos2(0.0, 0.0), size.to_pos2());
    let (from, to) = (pos2(place(), place()), pos2(place(), place()));
    let drawn = drawn_box(area, from, to);
    assert!(drawn.is_finite());
    // Straight above or below the press a box may go either way: 0 and the 0 under it are one place and two signs.
    assert!((drawn.left() == from.x) | (drawn.right() == from.x));
    assert!((drawn.top() == from.y) | (drawn.bottom() == from.y));
    assert!((to.x <= from.x) | (drawn.left() == from.x));
    assert!((to.x >= from.x) | (drawn.right() == from.x));
    assert!((to.y <= from.y) | (drawn.top() == from.y));
    assert!((to.y >= from.y) | (drawn.bottom() == from.y));
    kani::cover!((to.x < from.x) & (to.y > from.y) & (drawn.width() > 10.0), "down and to the left");
    kani::cover!(to == from, "a press alone");
}

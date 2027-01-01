//! Where the pointer holds a window by its header (`held_by_the_header`).
//!
//! **Whose numbers these are.** `hold_on_head` hands over the width of a floating window, 0 for one that has no place, and the pointer's distance from the corner of the window whose title it
//! holds. The proof takes any width, and any hold that is no NaN: a difference of two places on the screen is none.
use super::*;

/// `held_by_the_header` for a window of **any** width, NaN and both infinities included, held **anywhere**: no panic, a hold on the header beside its buttons stays, and any other comes to the
/// middle of the header's height, at least a header's height from its left end and clear of the buttons.
#[kani::proof]
fn a_window_is_held_by_its_header_clear_of_the_buttons() {
    let (wide, hold): (f32, Vec2) = (kani::any(), vec2(kani::any(), kani::any()));
    kani::assume(!hold.x.is_nan() & !hold.y.is_nan());
    let found = held_by_the_header(wide, hold);
    if found == hold {
        assert!((hold.y <= HIGHEST_HEAD) & ((hold.x <= HEAD_H) | (hold.x <= wide - BUTTONS_W)));
    } else {
        assert!((found.x >= HEAD_H) & (found.y == HEAD_H / 2.0));
        assert!((found.x == HEAD_H) | (found.x <= wide - BUTTONS_W));
        assert!((hold.y > HIGHEST_HEAD) | (hold.x > HEAD_H));
    }
    kani::cover!(wide.is_nan() & (found == hold), "a window of no width");
    kani::cover!((found.x < hold.x) & (found.x > HEAD_H), "a hold on the buttons");
    kani::cover!((found.x > hold.x) & (hold.x > 0.0), "a hold on an upright header");
}

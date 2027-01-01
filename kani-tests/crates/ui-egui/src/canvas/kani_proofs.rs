//! What the rulers and the scroll bar leave of the drawing area (`part_beside`).
//!
//! **What rests on it.** The drawing area of a window is a rectangle of finite numbers some points wide and high, which the button of an action tag is moved into (`edit/action_tags`), and
//! by whose height the box drawn in Pan & Zoom divides (`panes/pan_zoom`).
use super::*;

/// `part_beside` for **any** room on the screen, one of no size and one turned inside out included, with or without rulers: a rectangle of 16 points or more each way, but for the rounding
/// of a sum, that begins past the rulers and ends at the scroll bar where the room is large enough.
#[kani::proof]
fn a_drawing_area_is_never_without_a_size() {
    let place = || {
        let at: f32 = kani::any();
        kani::assume((-65_536.0 <= at) & (at <= 65_536.0));
        at
    };
    let bounds = Rect::from_min_max(egui::pos2(place(), place()), egui::pos2(place(), place()));
    let rulers = if kani::any() { grid::RULER_THICKNESS } else { 0.0 };
    let area = part_beside(bounds, rulers, 16.0);
    assert!(area.is_finite() & (area.width() > 15.99) & (area.height() > 15.99));
    assert!((area.left() == bounds.left() + rulers) & (area.top() == bounds.top() + rulers));
    assert!(((area.right() == bounds.right() - 16.0) & (area.bottom() == bounds.bottom())) | (bounds.width() < 54.1) | (bounds.height() < 38.1));
    kani::cover!((bounds.width() < 0.0) & (area.left() == bounds.left()), "a room turned inside out");
    kani::cover!((area.width() > 800.0) & (area.height() > 600.0) & (rulers > 0.0), "a window with rulers");
}

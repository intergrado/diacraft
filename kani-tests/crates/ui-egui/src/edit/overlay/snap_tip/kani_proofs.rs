//! Where the tip by the pointer stands that names what a drag is held to (`placed`).
use super::*;

/// A place on the screen in quarters of a point, up to 2,048 points.
fn quarters() -> f32 {
    f32::from(kani::any::<u16>() & 8191) / 4.0
}

/// `placed` in a drawing area at the corner of the screen, for a pointer and a point held anywhere on it and a tip of any size to 512 points: the tip has its size, stands in the area wherever the
/// area holds it, begins at the area's corner else, and is clear of the pointer where any of the four places round the pointer is.
#[kani::proof]
#[kani::unwind(5)]
fn a_tip_stands_in_the_drawing_area() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(quarters(), quarters()));
    let pointer = pos2(quarters(), quarters());
    let held = if kani::any() { Some(pos2(quarters(), quarters())) } else { None };
    let size = vec2(f32::from(kani::any::<u16>() & 2047) / 4.0, f32::from(kani::any::<u16>() & 127) / 4.0);
    let tip = placed(area, pointer, held, size);
    assert!((tip.width() == size.x) & (tip.height() == size.y));
    assert!((tip.left() >= area.left()) & (tip.top() >= area.top()));
    assert!((tip.right() <= area.right()) | ((size.x > area.width()) & (tip.left() == area.left())));
    assert!((tip.bottom() <= area.bottom()) | ((size.y > area.height()) & (tip.top() == area.top())));
    kani::cover!((tip.left() == pointer.x + AWAY.x) & (tip.top() == pointer.y + AWAY.y), "below and right of the pointer");
    kani::cover!((tip.right() < pointer.x) & (tip.bottom() < pointer.y), "above and left of it");
    kani::cover!((size.x > area.width()) & (area.width() > 1.0), "a tip wider than the area");
}

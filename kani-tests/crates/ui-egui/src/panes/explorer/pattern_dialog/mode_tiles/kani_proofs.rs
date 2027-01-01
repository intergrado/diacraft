//! Kani harness of the bent line in the picture of a line pattern.

use super::*;

/// Any number that a sine or a cosine may be.
fn any_wave(_turn: f32) -> f32 {
    let found: f32 = kani::any();
    kani::assume((-1.0 <= found) & (found <= 1.0));
    found
}

/// The way as it is, in place of the same way with a length of 1: `Vec2::normalized` divides by a square root that Kani has no model of.
fn as_it_is(way: Vec2) -> Vec2 {
    way
}

/// [`bend`] in a tile's picture at **every** place of a window of 16,384 points, for **every** share of the way across, whatever the sine and the cosine are: a place in the picture, to a hundredth of a
/// point, and a way that goes to the right by the width of the picture, so that its length is above 0 and it has a direction.
#[kani::proof]
#[kani::stub(f32::sin, any_wave)]
#[kani::stub(f32::cos, any_wave)]
#[kani::stub(Vec2::normalized, as_it_is)]
fn a_place_on_the_bent_line_lies_in_its_picture() {
    let (x, y, along): (f32, f32, f32) = (kani::any(), kani::any(), kani::any());
    kani::assume((0.0 <= x) & (x <= 16_384.0) & (0.0 <= y) & (y <= 16_384.0));
    kani::assume((0.0 <= along) & (along <= 1.0));
    let picture = Rect::from_min_max(pos2(x, y), pos2(x + TILE.x - 2.0 * EDGE, y + TILE.y - 2.0 * EDGE));
    let (place, way) = bend(picture, along);
    assert!((picture.left() - 0.01 <= place.x) & (place.x <= picture.right() + 0.01));
    assert!((picture.top() <= place.y) & (place.y <= picture.bottom()));
    assert!(way.x > 59.0 && way.x < 61.0 && way.y.is_finite());
    kani::cover!((along == 1.0) & (x > 100.0), "the end of the line");
}

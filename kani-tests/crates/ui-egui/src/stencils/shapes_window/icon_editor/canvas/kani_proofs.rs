//! Kani harness of the point of the icon editor that the pointer is on.

use super::*;

/// [`point`] for squares of **every** whole size the editor gives them, 8 to 16 points, and for **every** place of the pointer, one that is no number too: a column and a row within 4,096 of the
/// picture, for a pointer on the squares, their far edge left out, a point that the picture holds, and none for one a hundredth of a point beside them.
#[kani::proof]
fn a_pointer_on_the_squares_is_on_a_point_of_the_picture() {
    let cell = f32::from(kani::any::<u8>());
    kani::assume((8.0 <= cell) & (cell <= 16.0));
    let place: f32 = kani::any();
    let wide = cell * SIDE as f32;
    let (column, row) = point(Rect::from_min_size(Pos2::ZERO, vec2(wide, wide)), pos2(place, 0.0), cell);
    assert!((-4_096 <= column) & (column <= 4_096) & (row == 0));
    assert!(!((0.0 <= place) & (place < wide)) | ((0 <= column) & (column <= LAST)));
    assert!(!(place <= -0.01) | (column < 0));
    kani::cover!((column == LAST) & (cell == 16.0), "the last column");
    kani::cover!(place.is_nan(), "a place that is no number");
}

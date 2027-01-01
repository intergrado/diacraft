use egui::{Rect, pos2, vec2};

use super::placed;

/// The tip stays in the drawing area and never hides the pointer or the point held, in the middle and in every corner of the area.
#[test]
fn the_tip_stays_in_the_area_and_hides_neither_the_pointer_nor_the_point() {
    let area = Rect::from_min_size(pos2(100.0, 100.0), vec2(600.0, 400.0));
    let size = vec2(150.0, 22.0);
    for pointer in [
        area.center(),
        area.left_top() + vec2(2.0, 2.0),
        area.right_top() + vec2(-2.0, 2.0),
        area.left_bottom() + vec2(2.0, -2.0),
        area.right_bottom() - vec2(2.0, 2.0),
    ] {
        for held in [None, Some(pointer), Some(pointer + vec2(8.0, -8.0)), Some(pointer + vec2(-8.0, 8.0))] {
            let tip = placed(area, pointer, held, size);
            assert!(area.expand(0.01).contains_rect(tip), "{pointer:?} {held:?}: {tip:?}");
            assert!(!tip.contains(pointer), "{pointer:?} {held:?}: the pointer is hidden by {tip:?}");
            assert!(held.is_none_or(|p| !tip.expand(6.0).contains(p)), "{pointer:?} {held:?}: the point is hidden by {tip:?}");
            assert_eq!(tip.size(), size);
        }
    }
    // An area too small for the tip still gets one, at its top left.
    let small = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 20.0));
    assert_eq!(placed(small, small.center(), None, size).min, small.min);
}

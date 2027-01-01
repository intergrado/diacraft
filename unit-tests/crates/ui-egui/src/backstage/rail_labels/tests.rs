use egui::{Rect, pos2, vec2};

use super::*;

#[test]
fn the_column_is_as_wide_as_its_widest_label_needs_within_its_bounds() {
    assert_eq!(column_width(10.0), NARROWEST);
    assert_eq!(column_width(100.0), 100.0 + 2.0 * MARGIN);
    assert_eq!(column_width(1000.0), WIDEST);
}

#[test]
fn two_lines_of_a_label_lie_under_the_icon_and_inside_the_entry() {
    for height in [48.0, 55.0, 62.0, 70.0] {
        let entry = Rect::from_min_size(pos2(0.0, 0.0), vec2(147.0, height));
        let (icon, top) = places_of_entry(entry, 28.0, 2);
        assert!(icon.top() >= entry.top() && icon.bottom() <= top, "{height}: the icon {icon:?} over the label at {top}");
        assert!(top + 28.0 <= entry.bottom(), "{height}: the label ends below the entry");
    }
}

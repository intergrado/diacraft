//! The row of page tabs divided between its tabs and the lower scroll bar (`Row::split`).
//!
//! **Whose numbers these are.** `lower_bar_in_row` hands over the rectangle that egui gives the row, and the thickness of the bar, 16 or 24.
use super::*;

/// Farther than any place on a screen, in points.
const FARTHEST: f32 = 65_536.0;

/// `Row::split` for **any** row on the screen, one turned inside out included, and **any** thickness, NaN and both infinities included: no panic, and either the tabs have the whole row, or from
/// left to right stand 160 points or more of tabs, the divider and a bar of 96 to 320 points, all in the row.
#[kani::proof]
fn a_row_is_its_tabs_the_divider_and_the_bar_side_by_side() {
    let row = Rect::from_min_max(pos2(kani::any(), kani::any()), pos2(kani::any(), kani::any()));
    let on_the_screen = |v: f32| (-FARTHEST <= v) & (v <= FARTHEST);
    kani::assume(on_the_screen(row.min.x) & on_the_screen(row.min.y) & on_the_screen(row.max.x) & on_the_screen(row.max.y));
    let thick: f32 = kani::any();
    let parts = Row::split(row, thick);
    if let (Some(divider), Some(bar)) = (parts.divider, parts.bar) {
        assert!((parts.tabs.min == row.min) & (parts.tabs.bottom() == row.bottom()));
        assert!(parts.tabs.width() >= LEAST_TABS);
        assert!((parts.tabs.right() < divider) & (divider < bar.left()) & (bar.right() < row.right()));
        assert!((bar.width() > 95.9) & (bar.width() < 320.1) & (thick > 0.0));
    } else {
        assert!((parts.tabs == row) & parts.divider.is_none() & parts.bar.is_none());
    }
    kani::cover!(parts.bar.is_some(), "a row with a bar");
    kani::cover!(parts.bar.is_none() & (row.width() > 200.0) & (thick == 16.0), "a row that is too short");
    kani::cover!(thick.is_nan(), "a bar of no thickness");
}

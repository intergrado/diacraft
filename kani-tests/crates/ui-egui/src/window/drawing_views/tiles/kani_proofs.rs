//! The row of page tabs at the foot of a window among tiles (`with_page_tabs`).
use egui::pos2;

use super::*;

/// `with_page_tabs` for **any** finite rectangle that is not turned inside out, one lower than the row included: the drawing and the row lie one over the other in it and fill it, and the
/// row takes no more than its height.
#[kani::proof]
fn a_window_is_its_drawing_over_its_row_of_tabs() {
    let bounds = Rect::from_min_max(pos2(kani::any(), kani::any()), pos2(kani::any(), kani::any()));
    kani::assume(bounds.is_finite() & (bounds.left() <= bounds.right()) & (bounds.top() <= bounds.bottom()));
    let (above, foot) = with_page_tabs(bounds);
    assert!((above.min == bounds.min) & (foot.max == bounds.max) & (above.bottom() == foot.top()));
    assert!((above.right() == bounds.right()) & (foot.left() == bounds.left()));
    assert!((bounds.top() <= foot.top()) & (foot.top() <= bounds.bottom()));
    assert!((foot.top() == bounds.top()) | (foot.top() == bounds.bottom() - ROW_H));
    kani::cover!((above.height() == 0.0) & (foot.height() > 1.0), "a window lower than the row");
    kani::cover!((above.height() > 500.0) & (foot.height() == ROW_H), "a window with room");
}

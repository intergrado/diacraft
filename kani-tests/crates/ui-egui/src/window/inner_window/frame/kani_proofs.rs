//! The strips and corners by which a floating window is sized (`handle`).
use egui::pos2;

use super::*;

/// `handle` for each side and corner of **any** window on a grid of eighths of a point that is 20 points or more each way, as every window is (`Window::least`): the strip lies in the window
/// and is not turned inside out, 4 points thick along a side and 10 points square at a corner, and a side's strip leaves the corners free.
#[kani::proof]
fn the_strips_that_size_a_window_lie_inside_it() {
    let eighths = || f32::from(kani::any::<i16>()) / 8.0;
    let rect = Rect::from_min_max(pos2(eighths(), eighths()), pos2(eighths(), eighths()));
    kani::assume((rect.width() >= 2.0 * CORNER) & (rect.height() >= 2.0 * CORNER));
    let edges = Edges::ALL[usize::from(kani::any::<u8>() & 7)];
    let strip = handle(rect, edges);
    assert!((rect.left() <= strip.left()) & (strip.left() <= strip.right()) & (strip.right() <= rect.right()));
    assert!((rect.top() <= strip.top()) & (strip.top() <= strip.bottom()) & (strip.bottom() <= rect.bottom()));
    if (edges.left | edges.right) & (edges.top | edges.bottom) {
        assert!((strip.width() == CORNER) & (strip.height() == CORNER));
    } else if edges.left | edges.right {
        assert!((strip.width() == EDGE) & (strip.top() == rect.top() + CORNER) & (strip.bottom() == rect.bottom() - CORNER));
    } else {
        assert!((strip.height() == EDGE) & (strip.left() == rect.left() + CORNER) & (strip.right() == rect.right() - CORNER));
    }
    kani::cover!(edges.right & edges.bottom, "the lower right corner");
    kani::cover!((strip.height() == 0.0) & edges.left, "a window with no side between its corners");
}

//! Whether two boxes of a tile's paths share area (`overlap`), for every `f64` corner: the same either way round, true exactly when the insides of two
//! boxes with area meet, and false for boxes apart or touching at an edge.
//!
//! **Not a law:** that a box of no area (no width or no height) overlaps no box. A line's box lying across a colour's box overlaps it, as the tile wants (a line path over a
//! colour is over it): a box of no width, (1, 0) to (1, 2), against (0, 0) to (2, 2) gives true.
use super::*;
use crate::edit::geom::overlap;

/// A box of any four `f64` corners, NaN and the infinities included.
fn any_box() -> (P, P) {
    ((kani::any(), kani::any()), (kani::any(), kani::any()))
}

/// `overlap` for **every** two boxes: the same either way round.
#[kani::proof]
fn two_boxes_overlap_alike_either_way_round() {
    let (a, b) = (any_box(), any_box());
    let over = overlap(a, b);
    assert!(over == overlap(b, a));
    kani::cover!(over, "boxes that overlap");
    kani::cover!(!over, "boxes that do not");
}

/// `overlap` for every two boxes with area (each corner below and left of the other, so no NaN): true exactly when their insides meet, that is when on each axis the higher of
/// the two lower edges is below the lower of the two upper edges.
#[kani::proof]
fn boxes_with_area_overlap_exactly_when_their_insides_meet() {
    let (a, b) = (any_box(), any_box());
    kani::assume((a.0.0 < a.1.0) & (a.0.1 < a.1.1) & (b.0.0 < b.1.0) & (b.0.1 < b.1.1));
    let meet = |low: (f64, f64), high: (f64, f64)| low.0.max(low.1) < high.0.min(high.1);
    let inside = meet((a.0.0, b.0.0), (a.1.0, b.1.0)) && meet((a.0.1, b.0.1), (a.1.1, b.1.1));
    let over = overlap(a, b);
    assert!(over == inside);
    kani::cover!(over & (a.0.0 < b.0.0) & (b.1.0 < a.1.0), "one box across the middle of the other");
    kani::cover!(!over & (a.1.0 == b.0.0), "boxes side by side");
}

/// `overlap` for **every** two boxes apart on an axis or touching at an edge (one's upper edge at or below the other's lower edge): false.
#[kani::proof]
fn boxes_apart_or_touching_at_an_edge_do_not_overlap() {
    let (a, b) = (any_box(), any_box());
    let apart = (a.1.0 <= b.0.0) | (b.1.0 <= a.0.0) | (a.1.1 <= b.0.1) | (b.1.1 <= a.0.1);
    kani::assume(apart);
    assert!(!overlap(a, b));
    kani::cover!((a.1.0 == b.0.0) & (a.0.1 < b.1.1) & (b.0.1 < a.1.1), "boxes touching at an edge");
}

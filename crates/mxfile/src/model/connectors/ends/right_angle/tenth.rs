//! The tenths of a px that draw.io rounds the places of its routers to (S-R64).

use crate::read::geom::{Pt, Rect};

/// `v` to a tenth, a half going up.
pub(super) fn tenth(v: f64) -> f64 {
    (v * 10.0 + 0.5).floor() / 10.0
}

/// Both coordinates of `p` to a tenth.
pub(super) fn tenth_point(p: Pt) -> Pt {
    Pt { x: tenth(p.x), y: tenth(p.y) }
}

/// The corner and the sides of `r` to a tenth, each on its own.
pub(super) fn tenth_rect(r: Rect) -> Rect {
    Rect { x: tenth(r.x), y: tenth(r.y), width: tenth(r.width), height: tenth(r.height) }
}

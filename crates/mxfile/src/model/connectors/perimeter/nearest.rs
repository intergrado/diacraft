//! The point of a line that is the nearest to another point.

use crate::read::geom::Pt;

/// The point of the line from `a` to `b` that is the nearest to `p`: `a` for a line of no length and for a point that is nowhere.
pub(super) fn nearest(a: Pt, b: Pt, p: Pt) -> Pt {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let t = ((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy);
    if !t.is_finite() {
        return a;
    }
    let t = t.clamp(0.0, 1.0);
    Pt { x: a.x + dx * t, y: a.y + dy * t }
}

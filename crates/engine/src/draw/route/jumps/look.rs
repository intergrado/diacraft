//! The segment one jump is written as, by the page's or the connector's `LineJumpStyle`.

use crate::draw::route::P;
use crate::draw::rows::Seg;

/// The looks 3 to 9 are polylines. Their points are shares of the jump: along the leg from where it starts, and off the leg.
const POLYLINES: [&[(f64, f64)]; 7] = [
    &[(0.0, 0.5), (1.0, 0.5)],
    &[(0.5, 0.5)],
    &[(0.25, 0.43), (0.75, 0.43)],
    &[(0.15, 0.35), (0.5, 0.5), (0.85, 0.35)],
    &[(0.1, 0.29), (0.35, 0.48), (0.65, 0.48), (0.9, 0.29)],
    &[(0.07, 0.25), (0.25, 0.43), (0.5, 0.5), (0.75, 0.43), (0.93, 0.25)],
    &[(0.05, 0.22), (0.19, 0.39), (0.39, 0.49), (0.61, 0.49), (0.81, 0.39), (0.95, 0.22)],
];

/// The segment of a jump of look `style` from `start` to `end`, on a leg that runs `way`, a unit vector, bulging to `side` on the page: a gap for 2, a polyline for 3 to 9, else
/// an arc. A connector that is `mirrored` has the other sign of an arc's bow.
pub(super) fn segment(style: u32, start: P, end: P, way: P, side: P, mirrored: bool) -> Seg {
    let long = (end.0 - start.0).hypot(end.1 - start.1);
    if style == 2 {
        return Seg::Move(end);
    }
    if let Some(shares) = usize::try_from(style).ok().and_then(|style| POLYLINES.get(style.checked_sub(3)?)) {
        let via = shares
            .iter()
            .map(|(along, off)| (start.0 + way.0 * along * long + side.0 * off * long, start.1 + way.1 * along * long + side.1 * off * long))
            .collect();
        return Seg::Poly { to: end, via };
    }
    // An arc's `A` is half the jump, negative to the left of the way the leg runs.
    let left = (-way.1, way.0);
    let page_bow = if side.0 * left.0 + side.1 * left.1 > 0.0 { -long / 2.0 } else { long / 2.0 };
    Seg::Arc { to: end, bow: if mirrored { -page_bow } else { page_bow } }
}

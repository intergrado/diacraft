//! Which chord and which side a jump takes by how its leg slants.

use super::crossed::NEAR;
use crate::draw::route::P;

/// A steep leg that goes sideways by less than this share of its rise, about 4.5 degrees off upright, is nearly upright.
const NEARLY_UPRIGHT: f64 = 0.08;

/// Whether the leg that runs `way`, a unit vector, is more than 45 degrees to the level: its jumps take the chord and the side of upright lines.
pub(super) fn is_steep(way: P) -> bool {
    way.1.abs() - way.0.abs() > NEAR
}

/// The side of the page that a jump on a leg that runs `way` bulges to, where `dir` is the page's or the connector's `DirX` and `DirY`. On a leg of 45 degrees or less, 0 and 1
/// are up and 2 is down. On a steeper one 0 and 1 are the side that looks up and 2 the side that looks down, and on a nearly upright one they are left and right.
pub(super) fn side_of(way: P, dir: (u32, u32)) -> P {
    let normal = (-way.1, way.0);
    let toward = |first: bool| if first { normal } else { (-normal.0, -normal.1) };
    let (code, first) = if !is_steep(way) {
        (dir.0, toward(normal.1 >= 0.0))
    } else if way.0.abs() < NEARLY_UPRIGHT * way.1.abs() {
        (dir.1, toward(normal.0 <= 0.0))
    } else {
        (dir.1, toward(normal.1 >= 0.0))
    };
    if code == 2 { (-first.0, -first.1) } else { first }
}

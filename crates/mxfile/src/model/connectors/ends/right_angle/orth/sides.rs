//! The side of each box an orthogonal route takes (S-R58 point 1; with a `portConstraint`, S-R30).

use super::super::Way;
use super::port::Port;
use crate::model::connectors::ends::{EAST, NORTH, SOUTH, WEST};

/// The sides an end may use.
#[derive(Clone, Copy)]
struct Allowed(u8);

impl Allowed {
    /// The sides named by `bits` of `port_sides`; 0 names any.
    fn of(bits: u8) -> Allowed {
        Allowed(if bits == 0 { NORTH | SOUTH | EAST | WEST } else { bits })
    }

    fn has(self, way: Way) -> bool {
        self.0 & way.bit() != 0
    }

    /// The one side allowed, when there is one alone.
    fn only(self) -> Option<Way> {
        [Way::Left, Way::Up, Way::Right, Way::Down].into_iter().find(|way| self.0 == way.bit())
    }

    /// `way`, or the other side of its axis when `way` is not allowed.
    fn or_opposite(self, way: Way) -> Way {
        if self.has(way) { way } else { way.opposite() }
    }
}

/// The side of the source and of the target. An end whose point is at an edge has that side. Any other has the first it may use of two: the sides that face the other box, one
/// level and one upright, in the order the free way between the boxes asks for.
pub(super) fn choose([from, to]: &[Port; 2], allowed: [u8; 2]) -> [Way; 2] {
    let [from_may, to_may] = allowed.map(Allowed::of);
    let (from_point, to_point) = (from.point_side(), to.point_side());
    let (a, b) = (from.bounds, to.bounds);
    let (left, up, right, down) = (a.x - b.right(), a.y - b.bottom(), b.x - a.right(), b.y - a.bottom());
    let level = if left >= right { Way::Left } else { Way::Right };
    let upright = if up >= down { Way::Up } else { Way::Down };
    let own = |may: Allowed, taken: Option<Way>, way: Way| if taken.is_none() { may.or_opposite(way) } else { way };
    let (hor_a, hor_b) = (own(from_may, from_point, level), own(to_may, to_point, level.opposite()));
    let (ver_a, ver_b) = (own(from_may, from_point, upright), own(to_may, to_point, upright.opposite()));
    let (across, tall) = (left.max(right) > 0.0, up.max(down) > 0.0);
    let order = if across && tall && from_may.has(hor_a) && to_may.has(ver_b) {
        [[hor_a, ver_a], [ver_b, hor_b]]
    } else if across && tall && from_may.has(ver_a) && to_may.has(hor_b) {
        [[ver_a, hor_a], [hor_b, ver_b]]
    } else if tall || !across {
        [[ver_a, hor_a], [ver_b, hor_b]]
    } else {
        [[hor_a, ver_a], [hor_b, ver_b]]
    };
    let [first, second] = order;
    let pick = |may: Allowed, taken: Option<Way>, [one, two]: [Way; 2]| taken.or_else(|| may.only()).unwrap_or(if may.has(one) { one } else { two });
    [pick(from_may, from_point, first), pick(to_may, to_point, second)]
}

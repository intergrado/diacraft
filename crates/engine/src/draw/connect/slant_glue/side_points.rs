//! Which connection points of a shape an end glued to the whole of it may stand on, and on which side of the shape each of them is (`docs/commands/connectors.md`, "The
//! point of a side").

use super::{Box2, P, side_middle};
use crate::draw::glue::{AT_POINT, MAX_SPOTS, point_way};
use crate::draw::read::{ConnectionPoint, Reader};
use crate::draw::route::{Dir, distance};
use crate::draw::route_clear::Quad;

use super::share::Whole;

/// A point farther than this from every side of its box, as a share of the box's extent across that side, stands well inside the shape: no end is put on it where it faces no way ([`super::joint`]
/// has the shapes with no other).
const NEAR_SHARE: f64 = 0.25;

/// A point inside the box nearer than this to a side across and to one up or down, as shares of the box's extents, stands by a corner.
const CORNER_SHARE: f64 = 0.125;

/// Shares closer than this are equal.
const SAME: f64 = 1.0e-9;

/// Pairs whose ways across the page, or whose distances from the middles of their sides, differ by less than this are as near, in drawing units.
const AS_NEAR: f64 = 1.0e-6;

/// The most of a unit vector off an axis that a direction along that axis has.
const ALONG: f64 = 1.0e-6;

/// The side of box `of` that the place `at` is on, as the way out of it: the side whose line it stands on, or the nearest one for a place inside the box near a side. A place at or by a
/// corner is on the left or the right side. `None` for a place well inside the box, and for one that is no place.
pub(crate) fn side_at((lo, hi): Box2, at: P) -> Option<Dir> {
    let (w, h) = (hi.0 - lo.0, hi.1 - lo.1);
    let level = nearer((at.0 - lo.0) / w, Dir::Left, Dir::Right)?;
    let upright = nearer((at.1 - lo.1) / h, Dir::Down, Dir::Up)?;
    let on_line = |(share, _): (f64, Dir), extent: f64| share * extent <= AT_POINT;
    let by_corner = level.0 <= CORNER_SHARE && upright.0 <= CORNER_SHARE;
    match (on_line(level, w), on_line(upright, h)) {
        (true, _) => Some(level.1),
        (false, true) => Some(upright.1),
        _ if by_corner => Some(level.1),
        _ if level.0.min(upright.0) > NEAR_SHARE + SAME => None,
        _ => Some(if level.0 <= upright.0 { level.1 } else { upright.1 }),
    }
}

/// How far in from the nearer of two sides a place is that lies at `share` of the way from the `low` one to the `high` one, and that side. `None` for no number.
fn nearer(share: f64, low: Dir, high: Dir) -> Option<(f64, Dir)> {
    share.is_finite().then(|| if share <= 0.5 { (share.max(0.0), low) } else { ((1.0 - share).max(0.0), high) })
}

/// Whether a connector may end on one of `points` of the shape whose four corners are `corners`: not every one of them stands well inside its box. A shape with no box offers what it has.
pub(crate) fn offers_a_point(corners: &Quad, points: &[ConnectionPoint]) -> bool {
    points.iter().any(|p| !is_well_inside(corners, (p.x, p.y)))
}

/// Whether `at` is a quarter of the box of four `corners`, in order round it, or more from each side of it.
pub(super) fn is_well_inside(corners: &Quad, at: P) -> bool {
    let [origin, right, _, up] = *corners;
    let share = |to: P| {
        let (along, off) = ((to.0 - origin.0, to.1 - origin.1), (at.0 - origin.0, at.1 - origin.1));
        (along.0 * off.0 + along.1 * off.1) / (along.0 * along.0 + along.1 * along.1)
    };
    [share(right), share(up)].iter().all(|share| (NEAR_SHARE - SAME..=1.0 - NEAR_SHARE + SAME).contains(share))
}

/// The places of the connection points `points` of shape `whole` that stand on side `side` of its box, in the order of their rows: a point that faces a way is on the side that a connector
/// leaves it by, or on the one it stands at where its way says none ([`beside_its_way`]), and any other on the one it stands at ([`side_at`]). A point well inside the box counts where it faces a
/// way and no other point of the side stands in front of it.
pub(super) fn on_side_of(reader: &Reader<'_>, whole: &Whole<'_>, points: &[ConnectionPoint], side: Dir) -> Vec<P> {
    let corners = reader.corners(whole.at);
    let side_of = |p: &ConnectionPoint, is_inside: bool| match Dir::from_vector(p.dir_x, p.dir_y) {
        Some(own) => beside_its_way(whole.in_box, p, own).or_else(|| point_way(reader, whole.at, p, (p.x, p.y)).map(|way| way.dir)),
        None if is_inside => None,
        None => side_at(whole.in_box, (p.x, p.y)),
    };
    let on = |p: &ConnectionPoint| {
        let is_inside = is_well_inside(&corners, (p.x, p.y));
        (side_of(p, is_inside) == Some(side)).then_some(((p.x, p.y), is_inside))
    };
    let all: Vec<(P, bool)> = points.iter().filter_map(on).collect();
    let is_behind = |at: P| all.iter().any(|(other, is_inside)| !is_inside && stands_before(*other, at, side));
    all.iter().filter(|(at, is_inside)| !is_inside || !is_behind(*at)).map(|(at, _)| *at).collect()
}

/// Whether every way along level and upright legs that comes to side `side` from outside is as short to `one` as to `other`, or shorter: `one` stands farther out, by as much as it stands aside.
fn stands_before(one: P, other: P, side: Dir) -> bool {
    let (x, y) = side.vector();
    let by = (one.0 - other.0, one.1 - other.1);
    let (out, aside) = (by.0 * x + by.1 * y, (by.0 * y - by.1 * x).abs());
    aside <= out + AS_NEAR
}

/// The side of the box `of` that `point`, which faces the way `own`, stands at, where that way does not say it: a point in the middle of a side that faces along it is on that side, and one beside
/// the box, whose way runs past it, on the side it is nearer to of the two that it faces. `None` for any other point.
fn beside_its_way((lo, hi): Box2, point: &ConnectionPoint, own: Dir) -> Option<Dir> {
    let is_level = own.horizontal();
    let (along, low, high) = if is_level { (point.x, lo.0, hi.0) } else { (point.y, lo.1, hi.1) };
    let (across, near, far) = if is_level { (point.y, lo.1, hi.1) } else { (point.x, lo.0, hi.0) };
    let least = ALONG * point.dir_x.hypot(point.dir_y);
    let off = if is_level { point.dir_y } else { point.dir_x };
    if off.abs() > least {
        return None;
    }
    if across < near - AT_POINT || across > far + AT_POINT {
        return match (is_level, along <= (low + high) / 2.0) {
            (true, true) => Some(Dir::Left),
            (true, false) => Some(Dir::Right),
            (false, true) => Some(Dir::Down),
            (false, false) => Some(Dir::Up),
        };
    }
    let is_between = along > low + AT_POINT && along < high - AT_POINT;
    let on_side = (across - near).abs().min((across - far).abs()) <= AT_POINT;
    if is_between && on_side { side_at((lo, hi), (point.x, point.y)) } else { None }
}

/// The connection point of each side of the shape `whole` that has one, of its connection points `points`, with the way out of the side: of several on a side the one nearest its middle.
pub(crate) fn one_on_each_side(reader: &Reader<'_>, whole: &Whole<'_>, points: &[ConnectionPoint]) -> Vec<(P, Dir)> {
    let points = points.get(..MAX_SPOTS).unwrap_or(points);
    let on = |side: Dir| {
        let middle = side_middle(whole.in_box, side);
        shortest_pair([&on_side_of(reader, whole, points, side), &[middle]], [middle; 2]).map(|(at, _)| (at, side))
    };
    [Dir::Right, Dir::Up, Dir::Left, Dir::Down].into_iter().filter_map(on).collect()
}

/// The place of `first` and the place of `second` that the way along level and upright legs is shortest between. Of pairs as short it is the one with the least way across the page, of
/// those the one nearest `middles`, the middles of the two sides, the two distances added together, and of those as near the first by `first` and then by `second`. `None` where either holds none,
/// and for numbers that are not ones.
pub(super) fn shortest_pair([first, second]: [&[P]; 2], middles: [P; 2]) -> Option<(P, P)> {
    let mut best: Option<(f64, [f64; 2], (P, P))> = None;
    for p in first {
        for q in second {
            let way = (q.0 - p.0).abs() + (q.1 - p.1).abs();
            let near = [(q.0 - p.0).abs(), distance(*p, middles[0]) + distance(*q, middles[1])];
            let better = best.is_none_or(|(least, nearest, _)| {
                let same = SAME * (1.0 + least);
                let nearer = near[0] < nearest[0] - AS_NEAR || (near[0] <= nearest[0] + AS_NEAR && near[1] < nearest[1] - AS_NEAR);
                way < least - same || (way <= least + same && nearer)
            });
            if way.is_finite() && better {
                best = Some((way, near, (*p, *q)));
            }
        }
    }
    best.map(|(_, _, pair)| pair)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/side_points/tests.rs"]
mod tests;

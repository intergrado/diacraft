//! The bends of a drawn route as the connector keeps them: straight and in line where draw.io's own rounding leaves them a little off,
//! and with no point that does nothing.

use crate::limits::MAX_COORD_PX;
use crate::read::geom::Pt;

/// How near an end a bend beside it is put exactly in line with it, in px: what draw.io's rounding of the bends alone leaves.
pub(super) const IN_LINE: f64 = 0.1;

/// Two places are one when they are this near, in px.
const SAME: f64 = 1.0e-6;

/// The most points a route may have.
const MOST_POINTS: usize = 4096;

/// Whether draw.io's bends can be a route: every number within the bounds of the pixels, and no more than [`MOST_POINTS`] points.
pub(super) fn usable(bends: &[Pt]) -> bool {
    // A number that is not finite is within no bounds.
    bends.len() <= MOST_POINTS && bends.iter().all(|p| p.x.abs() <= MAX_COORD_PX && p.y.abs() <= MAX_COORD_PX)
}

/// The bends from `begin` to `end`: with `squared`, one that is almost level or upright with the end beside it is put so; one at the place of the point before it is left out; and
/// unless `through`, as on a connector with waypoints or a curve, one on a straight leg too.
pub(super) fn tidy(begin: Pt, mut bends: Vec<Pt>, end: Pt, squared: bool, through: bool) -> Vec<Pt> {
    if squared {
        let count = bends.len();
        for (index, beside) in [(0, begin), (count.saturating_sub(1), end)] {
            if let Some(bend) = bends.get_mut(index) {
                if (bend.x - beside.x).abs() <= IN_LINE {
                    bend.x = beside.x;
                }
                if (bend.y - beside.y).abs() <= IN_LINE {
                    bend.y = beside.y;
                }
            }
        }
    }
    let mut kept: Vec<Pt> = Vec::with_capacity(bends.len());
    for bend in bends {
        let before = kept.last().copied().unwrap_or(begin);
        if (bend.x - before.x).abs() > SAME || (bend.y - before.y).abs() > SAME {
            kept.push(bend);
        }
    }
    if !through {
        kept = without_straight(begin, &kept, end);
    }
    kept
}

/// The bends that are not on a straight leg from the point before to the point after.
fn without_straight(begin: Pt, bends: &[Pt], end: Pt) -> Vec<Pt> {
    let mut kept: Vec<Pt> = Vec::with_capacity(bends.len());
    for (index, &bend) in bends.iter().enumerate() {
        let before = kept.last().copied().unwrap_or(begin);
        let after = bends.get(index + 1).copied().unwrap_or(end);
        let (a, b) = ((bend.x - before.x, bend.y - before.y), (after.x - bend.x, after.y - bend.y));
        let turns = (a.0 * b.1 - a.1 * b.0).abs() > SAME || a.0 * b.0 + a.1 * b.1 < 0.0;
        if turns {
            kept.push(bend);
        }
    }
    kept
}

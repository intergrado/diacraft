//! Where along a leg the connectors it crosses give it a jump.

use super::{Part, Settings, Side, carrier, clear_of_points, crossing, page_choice, spend};
use crate::draw::route::P;

/// The room for rounding in a length: two that are this near are the same.
pub(super) const NEAR: f64 = 1.0e-9;

/// One jump on a leg: how far from the start of the leg it begins, and how long it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hop {
    pub(super) from: f64,
    pub(super) long: f64,
}

/// The length of the straight piece from `a` to `b`.
fn run(a: P, b: P) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

/// Whether there is room for a jump whose half is `half` where `reach` is left: to the end of the leg that carries it, or to the end of the line it crosses.
fn has_room(reach: f64, half: f64) -> bool {
    reach >= half - NEAR
}

/// How far from the start of `leg`, of length `length`, the connectors of `near` cross it where `me` carries a jump of half `half`, in order. A jump needs half its chord to both
/// ends of the leg, and the line it crosses to go on as far past the crossing, measured along its route, bends and all. `None` when the budget of `work` is spent.
pub(super) fn places(me: &Part, leg: (P, P), length: f64, near: &[&&Part], page: &Settings, half: f64, work: &mut u64) -> Option<Vec<f64>> {
    let mut found = Vec::new();
    for other in near {
        if !spend(work, other.points.len()) {
            return None;
        }
        let upper = if me.stack > other.stack { Side::First } else { Side::Second };
        // How far along the route of `other` the leg of it looked at starts, and how long the route is.
        let (mut walked, mut total) = (0.0, None);
        for o in other.points.windows(2) {
            let step = run(o[0], o[1]);
            if let Some((_, ta, u)) = crossing(leg, (o[0], o[1])) {
                let choice = clear_of_points(page_choice(page.code, leg, (o[0], o[1]), upper), me, other);
                if carrier(choice, me.code, other.code) == Some(Side::First) {
                    let along = ta * length;
                    let at = walked + u * step;
                    let total = *total.get_or_insert_with(|| other.points.windows(2).map(|w| run(w[0], w[1])).sum::<f64>());
                    if has_room(along, half) && has_room(length - along, half) && has_room(at, half) && has_room(total - at, half) {
                        found.push(along);
                    }
                }
            }
            walked += step;
        }
    }
    found.sort_by(f64::total_cmp);
    Some(found)
}

/// The jumps over the crossings at the distances `places` of a leg, where one alone is `chord` long. Crossings nearer to one another than a chord share one jump, from half a
/// chord before the first to half a chord past the last; a chain of them counts from one to the next.
pub(super) fn hops(places: &[f64], chord: f64) -> Vec<Hop> {
    let mut groups: Vec<(f64, f64)> = Vec::new();
    for &at in places {
        match groups.last_mut() {
            Some((_, last)) if at - *last < chord - NEAR => *last = at,
            _ => groups.push((at, at)),
        }
    }
    // Where the pen is: at the start of the leg, then at the end of the last jump. Jumps a chord apart touch, and a jump may have just half its chord to the start of the leg. A jump
    // that begins where the pen is begins exactly there: a rounding must not put it behind, for a route that steps back is not read as legs and jumps.
    let mut pen = 0.0_f64;
    groups
        .into_iter()
        .map(|(first, last)| {
            let from = first - chord / 2.0;
            let hop = Hop { from: if from - pen < NEAR { pen } else { from }, long: (last - first) + chord };
            pen = hop.from + hop.long;
            hop
        })
        .collect()
}

//! Where a label stands that nobody moved: half way along the line its connector draws.

use super::native_point;
use crate::draw::route::P;
use crate::draw::rows::cubic;

/// Half way along the line that a connector through `corners` draws: half of the length of the curve for one that is `curved`.
pub(super) fn half_way(corners: &[P], curved: bool) -> Option<P> {
    if curved { half_way_along(&cubic::control_points(corners)) } else { native_point(corners, 0.5, 0.0) }
}

/// Half way along the curve on `control`.
pub(super) fn half_way_along(control: &[P]) -> Option<P> {
    native_point(&cubic::measured(control), 0.5, 0.0)
}

/// The lower left and upper right corners of the smallest upright box round the line that a connector through `corners` draws, a curve with its bulge.
pub(super) fn box_of(corners: &[P], curved: bool) -> Option<(P, P)> {
    let drawn = if curved { cubic::measured(&cubic::control_points(corners)) } else { corners.to_vec() };
    let (first, rest) = drawn.split_first()?;
    Some(rest.iter().fold((*first, *first), |(low, high), p| ((low.0.min(p.0), low.1.min(p.1)), (high.0.max(p.0), high.1.max(p.1)))))
}

/// The middle of the [`box_of`] that line: where another program puts the words of a connector ([`route_row::words_in_box`](diacraft_doc::route_row::words_in_box)).
pub(super) fn middle_of_box(corners: &[P], curved: bool) -> Option<P> {
    let (low, high) = box_of(corners, curved)?;
    let middle = (f64::midpoint(low.0, high.0), f64::midpoint(low.1, high.1));
    (middle.0.is_finite() && middle.1.is_finite()).then_some(middle)
}

/// The middle of the middle leg of a route, or the point itself for a route of no length: where a saved drawing may hold a label that nobody placed.
pub(super) fn middle_of(points: &[P]) -> Option<P> {
    let legs: Vec<(P, P)> = points.windows(2).filter_map(|w| Some((*w.first()?, *w.get(1)?))).collect();
    let length = |leg: &(P, P)| (leg.1.0 - leg.0.0).hypot(leg.1.1 - leg.0.1);
    let at = match legs.len() {
        0 => return points.first().copied(),
        n if n % 2 == 1 => n / 2,
        n => {
            let (a, b) = (n / 2 - 1, n / 2);
            if legs.get(b).map(length) > legs.get(a).map(length) { b } else { a }
        }
    };
    let (from, to) = *legs.get(at)?;
    Some(((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/text/label/automatic/tests.rs"]
mod tests;

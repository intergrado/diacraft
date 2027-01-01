//! The order in which the shapes of a page are drawn, so that an open call activity or sub-process covers nothing that lies in it.

use std::iter::successors;

use crate::limits::MAX_SUB_PROCESS_DEPTH;
use crate::raw::Bounds;

/// How far a shape may stick out of the box of a call activity and still lie in it, in units of the diagram.
const PLAY: f64 = 1.0;

/// Most pairs of a call activity and a shape beside it that are looked at, so that a file full of both does not take their product. The call activities past it keep their own places.
pub(super) const MAX_PAIRS: usize = 1 << 20;

/// A shape of a page as its order looks at it.
#[derive(Clone, Copy, Default)]
pub(super) struct Stacked {
    /// Its box, `None` when the file gives none that is valid.
    pub(super) bounds: Option<Bounds>,
    /// The place in the list of the expanded sub-process that holds it in the model.
    pub(super) holder: Option<usize>,
    /// Whether it is a call activity drawn open.
    pub(super) is_open_call: bool,
}

/// The places of `shapes` in the order they are drawn, and how many pairs were looked at.
///
/// What a call activity holds is another process's, so only the boxes say it: an open one comes before every shape whose box lies within its own. A sub-process comes before what it holds in the model.
/// No other shape moves, so shapes of one level keep the order of the file.
pub(super) fn containers_first(shapes: &[Stacked]) -> (Vec<usize>, usize) {
    // The place before which each shape has to come, its own for one that holds nothing.
    let mut keys: Vec<usize> = (0..shapes.len()).collect();
    let pairs = pull_calls(shapes, &mut keys);
    pull_holders(shapes, &mut keys);
    let mut order: Vec<(usize, bool, f64, usize)> = shapes
        .iter()
        .zip(&keys)
        .enumerate()
        .map(|(place, (shape, key))| (*key, *key == place, shape.bounds.map_or(f64::INFINITY, |bounds| area(&bounds)), place))
        .collect();
    // At one place those that moved there come first, the largest, which is round the others, before the rest.
    order.sort_by(|one, other| (one.0, one.1).cmp(&(other.0, other.1)).then_with(|| other.2.total_cmp(&one.2)).then_with(|| one.3.cmp(&other.3)));
    (order.into_iter().map(|(.., place)| place).collect(), pairs)
}

/// Moves the key of each open call activity down to the lowest of the shapes within its box, the smallest call first, so that one in another has its own by then. → the pairs looked at.
fn pull_calls(shapes: &[Stacked], keys: &mut [usize]) -> usize {
    let mut by_left: Vec<(Bounds, usize)> = shapes.iter().enumerate().filter_map(|(place, shape)| Some((shape.bounds?, place))).collect();
    by_left.sort_by(|(one, _), (other, _)| one.x.total_cmp(&other.x));
    let mut calls: Vec<(Bounds, usize)> =
        by_left.iter().copied().filter(|(_, place)| shapes.get(*place).is_some_and(|shape| shape.is_open_call)).collect();
    calls.sort_by(|(one, first), (other, second)| area(one).total_cmp(&area(other)).then_with(|| first.cmp(second)));
    let mut pairs = 0;
    for (round, call) in calls {
        let from = by_left.partition_point(|(bounds, _)| bounds.x < round.x - PLAY);
        for (inner, place) in by_left.iter().skip(from).take_while(|(bounds, _)| bounds.x <= round.x + round.width + PLAY) {
            if pairs == MAX_PAIRS {
                return pairs;
            }
            pairs += 1;
            let Some(key) = keys.get(*place).copied().filter(|_| *place != call && lies_in(inner, &round)) else { continue };
            if let Some(held) = keys.get_mut(call) {
                *held = (*held).min(key);
            }
        }
    }
    pairs
}

/// Moves the key of each sub-process down to the lowest of what it holds in the model.
fn pull_holders(shapes: &[Stacked], keys: &mut [usize]) {
    let holder = |place: usize| shapes.get(place).and_then(|shape| shape.holder);
    for place in 0..shapes.len() {
        let Some(key) = keys.get(place).copied() else { continue };
        for round in successors(holder(place), |round| holder(*round)).take(MAX_SUB_PROCESS_DEPTH) {
            if let Some(held) = keys.get_mut(round) {
                *held = (*held).min(key);
            }
        }
    }
}

fn area(bounds: &Bounds) -> f64 {
    bounds.width * bounds.height
}

/// Whether the box `inner` lies within the box `round`, with [`PLAY`] on each side.
fn lies_in(inner: &Bounds, round: &Bounds) -> bool {
    let is_within = |start: f64, length: f64, from: f64, over: f64| start >= from - PLAY && start + length <= from + over + PLAY;
    is_within(inner.x, inner.width, round.x, round.width) && is_within(inner.y, inner.height, round.y, round.height)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/drawn/placed/stacking/tests.rs"]
mod tests;

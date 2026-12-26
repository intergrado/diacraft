//! Where a token stands on the line of a flow as the page draws it.

use super::super::marks::between;
use crate::edit::geom::P;
use crate::edit::scene::Item;

/// The line of a flow that a token is seen on: the longest path that the page paints of it, with whether it runs from the end of the flow to its begin.
/// None where nothing of the flow is drawn.
pub(super) fn drawn_line(item: &Item) -> Option<(&[P], bool)> {
    let line = item.painted_paths().filter(|path| path.len() >= 2).max_by(|a, b| length_of(a).total_cmp(&length_of(b)))?;
    let against =
        item.ends.zip(line.first().zip(line.last())).is_some_and(|((begin, _), (first, last))| distance(*last, begin) < distance(*first, begin));
    Some((line, against))
}

/// The point of `path` that has `share` of its length behind it, `share` from 0 to 1. None for a path with no point.
pub(in super::super) fn point_at(path: &[P], share: f64) -> Option<P> {
    let share = if share.is_finite() { share.clamp(0.0, 1.0) } else { 0.0 };
    let mut left = length_of(path) * share;
    for (a, b) in path.iter().zip(path.iter().skip(1)) {
        let piece = distance(*a, *b);
        if piece > 0.0 && left <= piece {
            return Some(between(*a, *b, left / piece));
        }
        left -= piece;
    }
    // Rounding can leave a little over at the end; a path with no length is one point.
    if share >= 1.0 { path.last().copied() } else { path.first().copied() }
}

fn length_of(path: &[P]) -> f64 {
    path.iter().zip(path.iter().skip(1)).map(|(a, b)| distance(*a, *b)).sum()
}

fn distance(a: P, b: P) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/counters/paths/tests.rs"]
mod tests;

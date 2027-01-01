//! The direction of a flowchart: from the ways of its links, else from the spread of its nodes.

use diacraft_mermaid::Direction;

/// A place on the page, in drawing units, with y up.
pub(super) type Place = (f64, f64);

/// The direction for links that go from one place to another, as the text writes them, between nodes whose middles are `middles`. With no link a layered layout sets the nodes beside each
/// other across the direction.
pub(super) fn direction_of(links: &[(Place, Place)], middles: &[Place]) -> Direction {
    if links.is_empty() {
        let (across, down) = spread(middles);
        return if down > across { Direction::LeftToRight } else { Direction::TopToBottom };
    }
    let (right, down) =
        links.iter().fold((0.0, 0.0), |(right, down), ((from_x, from_y), (to_x, to_y))| (right + (to_x - from_x), down + (from_y - to_y)));
    match (f64::abs(right) > f64::abs(down), right > 0.0, down >= 0.0) {
        (true, true, _) => Direction::LeftToRight,
        (true, false, _) => Direction::RightToLeft,
        (false, _, true) => Direction::TopToBottom,
        (false, _, false) => Direction::BottomToTop,
    }
}

/// How far the places spread across and down.
fn spread(places: &[Place]) -> Place {
    let Some(&first) = places.first() else { return (0.0, 0.0) };
    let (low, high) = places.iter().fold((first, first), |(low, high), &(x, y)| ((low.0.min(x), low.1.min(y)), (high.0.max(x), high.1.max(y))));
    (high.0 - low.0, high.1 - low.1)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/write/direction/tests.rs"]
mod tests;

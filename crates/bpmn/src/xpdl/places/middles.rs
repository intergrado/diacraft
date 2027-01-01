//! Whether the points of the file are the middles of its shapes, and not their corners.

use super::board::{Board, Reading};
use crate::raw::{Bounds, Owner, Ref, Sort};

/// How much more than this two sizes differ for the shapes to say which it is.
const APART: f64 = 2.0;

/// How much two numbers of the file differ at most to be the same.
const SAME: f64 = 0.5;

/// How many pairs of shapes agree at least for the points to be middles, and how many times as many as agree the other way.
const LEAST_PAIRS: usize = 3;
const TIMES: usize = 3;

/// Takes the point of every shape for its middle when the flows show that it is, and works out its corner. Shapes of different sizes in a row are lined up by their middles, so numbers of
/// theirs that agree are middles.
pub(super) fn find(board: &mut Board<'_, '_>) {
    let (mut by_corner, mut by_middle) = (0_usize, 0_usize);
    for flow in board.raw.flows.iter().filter(|flow| matches!(flow.sort, Sort::Sequence(_))) {
        let ends = written(board, flow.sources.first()).zip(written(board, flow.target.as_ref()));
        let Some((from, to)) = ends else { continue };
        for (one, other) in [((from.x, from.width), (to.x, to.width)), ((from.y, from.height), (to.y, to.height))] {
            if (one.1 - other.1).abs() > APART {
                by_corner = by_corner.saturating_add(usize::from(is_same(one.0, other.0)));
                by_middle = by_middle.saturating_add(usize::from(is_same(one.0 + one.1 / 2.0, other.0 + other.1 / 2.0)));
            }
        }
    }
    if by_corner < LEAST_PAIRS || by_corner <= by_middle.saturating_mul(TIMES) {
        return;
    }
    for spot in &mut board.nodes {
        let (width, height) = spot.size;
        for point in [&mut spot.written, &mut spot.corner].into_iter().flatten() {
            *point = (point.0 - width / 2.0, point.1 - height / 2.0);
        }
    }
    board.readings.insert(Reading::ByMiddle);
}

/// The box the file gives the shape that `end` finds.
fn written(board: &Board<'_, '_>, end: Option<&Ref<'_>>) -> Option<Bounds> {
    let Some(Owner::Node(at)) = end?.found else { return None };
    board.nodes.get(at)?.written_bounds()
}

fn is_same(one: f64, other: f64) -> bool {
    (one - other).abs() <= SAME
}

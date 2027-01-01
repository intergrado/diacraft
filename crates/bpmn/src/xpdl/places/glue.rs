//! What the end of a connector is at: the page and the box of it.

use super::board::Board;
use super::spot::Spot;
use crate::raw::{Bounds, Origin, Owner, RawFlow};

/// The page of what `end` is, when that is drawn.
pub(super) fn page(board: &Board<'_, '_>, end: Owner) -> Option<usize> {
    spot(board, end)?.page
}

/// The box of what `end` is, when that is drawn and has a place by now.
pub(super) fn bounds(board: &Board<'_, '_>, end: Owner) -> Option<Bounds> {
    spot(board, end)?.bounds()
}

/// The page that the connector at `at` is on: that of its ends, when both are drawn and on one. One that ends on another connector is on the page of that one as well.
pub(super) fn page_of_flow(board: &Board<'_, '_>, at: usize) -> Option<usize> {
    let flow = shown(board, at)?;
    joined(flow, |end| match end {
        // Nothing ends on a connector that ends on another one itself.
        Owner::Flow(other) => joined(shown(board, other)?, |end| page(board, end)),
        _ => page(board, end),
    })
}

/// The connector at `at`, when it is not left out and the set it is in, if any, is open.
fn shown<'b, 'a>(board: &'b Board<'_, 'a>, at: usize) -> Option<&'b RawFlow<'a>> {
    let set = board.given.flows.get(at)?.set;
    let is_shown = set.is_none_or(|set| board.is_open.get(set) == Some(&true));
    board.raw.flows.get(at).filter(|flow| is_shown && !flow.is_left_out)
}

/// The page that both ends of `flow` are on, by `page`. An end that is glued to nothing is on that of the other.
fn joined(flow: &RawFlow<'_>, page: impl Fn(Owner) -> Option<usize>) -> Option<usize> {
    let (from, to) = (flow.sources.first()?.found?, flow.target?.found?);
    match (from, to) {
        (Owner::Point, end) | (end, Owner::Point) => page(end),
        _ => page(from).filter(|from| page(to) == Some(*from)),
    }
}

/// Where what `end` is stands, when it is drawn: a shape, or a pool or a lane with a frame.
fn spot<'b, 'a>(board: &'b Board<'_, 'a>, end: Owner) -> Option<&'b Spot<'a>> {
    match end {
        Owner::Node(at) => {
            let spot = board.nodes.get(at)?;
            // A group without a place is not drawn.
            let is_lost = board.raw.origin(at) == Some(Origin::Group) && spot.corner.is_none();
            (board.is_drawn(at) && !is_lost).then_some(spot)
        }
        Owner::Participant(at) => board.pools.get(at).filter(|_| board.is_framed(at)),
        Owner::Lane(at) => {
            let lane = *board.leaves.get(at)?;
            let pool = board.given.lanes.get(lane)?.pool;
            board.lanes.get(lane).filter(|_| board.is_framed(pool) && board.is_lane_drawn(lane))
        }
        _ => None,
    }
}

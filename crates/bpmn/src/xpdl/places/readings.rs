//! What the places of lanes and steps are counted from: the page, the pool or the lane.

use super::board::{Board, Reading};
use super::boxes::{holds, is_within, middle, plus};
use crate::model::Point;

/// How far a lane may lie past its pool.
const SPARE: f64 = 3.0;

/// What places are counted from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Counted {
    /// Every place from the page, as the standard says.
    FromPage,
    /// That of a lane from its pool's corner, any other from the page.
    LanesFromPool,
    /// That of a lane from its pool's corner, and that of a step from its lane's, or from its pool's when it names no lane.
    StepsFromLane,
}

/// Finds which way of counting puts most lanes in their pools and most steps in their lanes and pools, and counts the places of the whole file so. The standard's wins a tie, then the one
/// that moves the lanes alone.
pub(super) fn find(board: &mut Board<'_, '_>) {
    let counted = best([Counted::FromPage, Counted::LanesFromPool, Counted::StepsFromLane].map(|counted| score(board, counted)));
    if counted == Counted::FromPage {
        return;
    }
    let lanes: Vec<Option<Point>> = (0..board.lanes.len()).map(|at| lane(board, at, counted)).collect();
    let nodes: Vec<Option<Point>> = (0..board.nodes.len()).map(|at| shape(board, at, counted)).collect();
    let mut has_moved = false;
    for (spot, corner) in board.lanes.iter_mut().zip(lanes) {
        has_moved |= spot.corner != corner;
        spot.corner = corner;
    }
    for (spot, corner) in board.nodes.iter_mut().zip(nodes) {
        spot.corner = corner;
    }
    if has_moved {
        board.readings.insert(Reading::LanesFromPool);
    }
    if counted == Counted::StepsFromLane {
        board.readings.insert(Reading::StepsFromLane);
    }
}

/// The way of counting whose lanes and steps in place, given for each in the order of [`Counted`], are most together. The first of those with as many.
fn best([from_page, lanes_from_pool, steps_from_lane]: [(usize, usize); 3]) -> Counted {
    let total = |(lanes, steps): (usize, usize)| lanes.saturating_add(steps);
    let (page, lanes, steps) = (total(from_page), total(lanes_from_pool), total(steps_from_lane));
    if page >= lanes && page >= steps {
        Counted::FromPage
    } else if lanes >= steps {
        Counted::LanesFromPool
    } else {
        Counted::StepsFromLane
    }
}

/// How many lanes lie in their pools and how many steps in what they stand in, when places are counted so. What is in a set takes no part.
fn score(board: &Board<'_, '_>, counted: Counted) -> (usize, usize) {
    let lane_box = |at: usize| board.lanes.get(at)?.bounds_at(lane(board, at, counted)?);
    let is_in_pool = |at: &usize| {
        let pool = board.given.lanes.get(*at).and_then(|lane| board.pools.get(lane.pool)?.bounds());
        lane_box(*at).zip(pool).is_some_and(|(lane, pool)| is_within(&lane, &pool, SPARE))
    };
    let is_in_container = |at: &usize| {
        let Some((pool, named)) = board.home(*at).filter(|_| board.is_step(*at)) else { return false };
        let step = shape(board, *at, counted).and_then(|corner| board.nodes.get(*at)?.bounds_at(corner));
        let frame = || board.pools.get(pool).filter(|_| board.is_framed(pool))?.bounds();
        let container = named.and_then(lane_box).or_else(frame);
        step.zip(container).is_some_and(|(step, container)| holds(&container, middle(&step)))
    };
    let lanes = (0..board.lanes.len()).filter(is_in_pool).count();
    let steps = (0..board.nodes.len()).filter(is_in_container).count();
    (lanes, steps)
}

/// The corner on the page of the lane at `at`.
fn lane(board: &Board<'_, '_>, at: usize, counted: Counted) -> Option<Point> {
    let corner = board.lanes.get(at)?.corner?;
    if counted == Counted::FromPage {
        return Some(corner);
    }
    let pool = board.given.lanes.get(at).and_then(|lane| board.pools.get(lane.pool)?.corner);
    Some(plus(corner, pool.unwrap_or_default()))
}

/// The corner on the page of the shape at `at`. One that is no step is counted from the lane it names, if any.
fn shape(board: &Board<'_, '_>, at: usize, counted: Counted) -> Option<Point> {
    let corner = board.nodes.get(at)?.corner?;
    let Some((pool, named)) = board.home(at).filter(|_| counted == Counted::StepsFromLane) else { return Some(corner) };
    let from = named.and_then(|named| lane(board, named, counted)).or_else(|| board.pools.get(pool)?.corner);
    Some(plus(corner, from.unwrap_or_default()))
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/bpmn/src/xpdl/places/readings/kani_proofs.rs"]
mod kani_proofs;

//! The boxes of the pools and the lanes that the file gives none, or not all of.

use std::collections::HashSet;

use super::board::{Board, under};
use super::boxes::{laid, turn};
use super::spot::Spot;
use crate::geometry::Extent;
use crate::notes::xpdl_class;
use crate::raw::Bounds;

/// The space round the steps of a pool that is drawn round them.
const ROUND: f64 = 20.0;

/// Gives each pool on a page with places its box, and one to each lane it is drawn with. Those the file has a box for come first, since the others stand round their steps or under all that.
pub(super) fn stand(board: &mut Board<'_, '_>) {
    let (mut boxed, mut empty) = (Vec::new(), Vec::new());
    for (pool, members) in board.members().iter().enumerate() {
        if !board.is_framed(pool) || !board.is_on_placed_page(board.pools.get(pool)) {
            continue;
        }
        if let Some(bounds) = written(board, pool) {
            boxed.push((pool, bounds));
        } else if let Some(steps) = round(board, members) {
            boxed.push((pool, behind_strip(board, pool, &steps)));
            tell_pool(board, pool);
        } else {
            empty.push(pool);
        }
    }
    for (pool, bounds) in boxed {
        settle(board, pool, bounds);
    }
    if !empty.is_empty() {
        lay_under(board, &empty);
    }
}

/// The box round the pool at `pool` and all its lanes that the file shows and gives a box.
fn written(board: &Board<'_, '_>, pool: usize) -> Option<Bounds> {
    let mut extent = Extent::default();
    let lanes = board.given.pools.get(pool)?.lanes.iter().filter_map(|lane| board.lanes.get(*lane)).filter(|lane| !lane.is_hidden());
    for bounds in lanes.chain(board.pools.get(pool)).filter_map(Spot::bounds) {
        extent.take_box(&bounds);
    }
    extent.bounds()
}

/// The box round the steps of `members` that have a place, with some space on each side.
fn round(board: &Board<'_, '_>, members: &[(usize, Option<usize>)]) -> Option<Bounds> {
    let mut extent = Extent::default();
    for bounds in members.iter().filter(|(node, _)| board.is_step(*node)).filter_map(|(node, _)| board.nodes.get(*node)?.bounds()) {
        extent.take_box(&bounds);
    }
    let Bounds { x, y, width, height } = extent.bounds()?;
    Some(Bounds { x: x - ROUND, y: y - ROUND, width: width + 2.0 * ROUND, height: height + 2.0 * ROUND })
}

/// `bounds` with the strip of the name of the pool at `pool` before it.
fn behind_strip(board: &Board<'_, '_>, pool: usize, bounds: &Bounds) -> Bounds {
    let is_vertical = board.is_vertical(pool);
    let ((along, across), (length, thickness)) = (turn((bounds.x, bounds.y), is_vertical), turn((bounds.width, bounds.height), is_vertical));
    laid((along - board.strip(), across), (length + board.strip(), thickness), is_vertical)
}

/// Puts the pool at `pool` in `bounds`, and each lane of it that has no box beside those that have one. Without any the lanes share what is behind the strip.
fn settle(board: &mut Board<'_, '_>, pool: usize, bounds: Bounds) {
    let is_vertical = board.is_vertical(pool);
    let lanes = board.lanes_of(pool);
    let mut boxed = Extent::default();
    let mut lacking = Vec::new();
    for lane in &lanes {
        match board.lanes.get(*lane).and_then(Spot::bounds) {
            Some(bounds) => boxed.take_box(&bounds),
            None => lacking.push(*lane),
        }
    }
    let mut whole = Extent::default();
    whole.take_box(&bounds);
    if let Some(others) = boxed.bounds() {
        let ((along, across), (length, thickness)) = (turn((others.x, others.y), is_vertical), turn((others.width, others.height), is_vertical));
        let thick = board.lane();
        let mut at = across + thickness;
        for lane in &lacking {
            let bounds = laid((along, at), (length, thick), is_vertical);
            whole.take_box(&bounds);
            put_lane(board, *lane, &bounds);
            at += thick;
        }
    } else {
        share(board, &lacking, &bounds, is_vertical);
    }
    if let Some((spot, bounds)) = board.pools.get_mut(pool).zip(whole.bounds()) {
        spot.stand(&bounds);
    }
}

/// Shares the pool that is `bounds` out among `lanes`, behind the strip of its name: as thick as the file says when it says so of each and they fit, else each as thick as the next.
fn share(board: &mut Board<'_, '_>, lanes: &[usize], bounds: &Bounds, is_vertical: bool) {
    let Some(count) = u32::try_from(lanes.len()).ok().filter(|count| *count > 0) else { return };
    let ((along, across), (length, thickness)) = (turn((bounds.x, bounds.y), is_vertical), turn((bounds.width, bounds.height), is_vertical));
    let strip = if length > board.strip() { board.strip() } else { 0.0 };
    let mut thick: Vec<f64> = lanes.iter().filter_map(|lane| board.lanes.get(*lane)).map(|lane| turn(lane.size, is_vertical).1).collect();
    if thick.iter().any(|thick| *thick <= 0.0) || thick.iter().sum::<f64>() > thickness {
        thick.fill(thickness / f64::from(count));
    }
    let mut at = across;
    for (lane, thick) in lanes.iter().zip(thick) {
        put_lane(board, *lane, &laid((along + strip, at), (length - strip, thick), is_vertical));
        at += thick;
    }
}

/// Puts the lane at `lane` where DiaCraft has chosen, and counts it.
fn put_lane(board: &mut Board<'_, '_>, lane: usize, bounds: &Bounds) {
    if let Some((spot, given)) = board.lanes.get_mut(lane).zip(board.given.lanes.get(lane)) {
        spot.stand(bounds);
        board.raw.notes.add(xpdl_class::PLACE_MADE, given.id);
    }
}

/// Puts `pools`, which nothing says a place of, one under the next under all else on their pages, each as long as the longest one there.
fn lay_under(board: &mut Board<'_, '_>, pools: &[usize]) {
    let (gap, usual, thick, longest) = (board.gap(), board.pool(), board.lane(), board.longest());
    let mut corners: Vec<(f64, f64)> = board.extents(&HashSet::new()).iter().map(|extent| under(extent, gap)).collect();
    for pool in pools {
        let page = board.pools.get(*pool).and_then(|pool| pool.page);
        let Some((corner, longest)) = page.and_then(|page| corners.get_mut(page).zip(longest.get(page))) else { continue };
        let is_vertical = board.is_vertical(*pool);
        let length = if *longest > 0.0 { *longest } else { usual };
        let lanes = u32::try_from(board.lanes_of(*pool).len()).map_or(1.0, f64::from).max(1.0);
        let bounds = laid(turn(*corner, is_vertical), (length, thick * lanes), is_vertical);
        tell_pool(board, *pool);
        settle(board, *pool, bounds);
        corner.1 = bounds.y + bounds.height + gap;
    }
}

/// Counts the pool at `pool` as one that DiaCraft has chosen the place of.
fn tell_pool(board: &mut Board<'_, '_>, pool: usize) {
    if let Some(pool) = board.raw.participants.get(pool) {
        board.raw.notes.add(xpdl_class::PLACE_MADE, pool.id);
    }
}

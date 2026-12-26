//! Pools whose steps are placed inside their lanes, and which have no place themselves.

use std::collections::{HashMap, HashSet};

use super::board::{Board, Reading, under};
use super::boxes::{laid, turn};
use crate::geometry::Extent;
use crate::raw::Bounds;

/// The space before the first step of a lane and after its last one, across it and along it.
const BESIDE: f64 = 8.0;

/// The space after the last step of a pool, along it.
const AFTER: f64 = 20.0;

/// What a pool without a place is to be, measured along and across it from where its lanes start.
struct Stack {
    pool: usize,
    /// Each lane, and how thick it is.
    lanes: Vec<(usize, f64)>,
    /// Each shape in it that has a place, and its corner.
    shapes: Vec<(usize, (f64, f64))>,
    /// How long its lanes are. `None` when no step says so.
    length: Option<f64>,
}

/// Works out the pools that have lanes and no place from the steps in them, and puts them one under the next under all else on their page.
pub(super) fn stand(board: &mut Board<'_, '_>) {
    let members = board.members();
    let loose = members.iter().enumerate().filter(|(pool, _)| is_loose(board, *pool));
    let stacks: Vec<Stack> = loose.map(|(pool, members)| measure(board, pool, members)).collect();
    if stacks.is_empty() {
        return;
    }
    let (strip, gap, usual) = (board.strip(), board.gap(), board.pool());
    let inside: HashSet<usize> = stacks.iter().flat_map(|stack| &stack.shapes).map(|(node, _)| *node).collect();
    let mut corners: Vec<(f64, f64)> = board.extents(&inside).iter().map(|extent| under(extent, gap)).collect();
    let mut longest = board.longest();
    for stack in &stacks {
        if let Some((longest, length)) = page_of(board, stack).and_then(|page| longest.get_mut(page)).zip(stack.length) {
            *longest = longest.max(strip + length);
        }
    }
    for stack in &stacks {
        let Some((corner, longest)) = page_of(board, stack).and_then(|page| corners.get_mut(page).zip(longest.get(page))) else { continue };
        let length = stack.length.unwrap_or_else(|| longest.max(usual) - strip);
        let bounds = place(board, stack, *corner, length);
        corner.1 = bounds.y + bounds.height + gap;
    }
    board.readings.insert(Reading::LanesWithoutPlace);
}

fn page_of(board: &Board<'_, '_>, stack: &Stack) -> Option<usize> {
    board.pools.get(stack.pool)?.page
}

/// Whether the pool at `pool` is drawn with lanes on a page with places, and neither it nor any lane of it has one.
fn is_loose(board: &Board<'_, '_>, pool: usize) -> bool {
    let lanes = board.given.pools.get(pool).map_or(&[][..], |pool| pool.lanes.as_slice());
    let has_place = || lanes.iter().filter_map(|lane| board.lanes.get(*lane)).any(|lane| lane.corner.is_some());
    let spot = board.pools.get(pool).filter(|spot| spot.corner.is_none());
    board.is_framed(pool) && board.is_on_placed_page(spot) && !board.lanes_of(pool).is_empty() && !has_place()
}

/// How large the pool at `pool` and its lanes are for `members`, the shapes in it with the lanes they name. The steps alone say so, and what else names a lane goes with its steps.
fn measure(board: &Board<'_, '_>, pool: usize, members: &[(usize, Option<usize>)]) -> Stack {
    let is_vertical = board.is_vertical(pool);
    let lanes = board.lanes_of(pool);
    let rows: HashMap<usize, usize> = lanes.iter().enumerate().map(|(row, lane)| (*lane, row)).collect();
    // A step stands in the lane it names, else in the first.
    let row = |lane: Option<usize>| lane.and_then(|lane| rows.get(&lane)).copied().unwrap_or_default();
    let turned = |node: usize| {
        let bounds = board.nodes.get(node)?.bounds()?;
        Some(laid((bounds.x, bounds.y), (bounds.width, bounds.height), is_vertical))
    };
    let boxed: Vec<(usize, usize, Bounds)> = members.iter().filter_map(|(node, lane)| Some((*node, row(*lane), turned(*node)?))).collect();
    let (mut whole, mut held) = (Extent::default(), vec![Extent::default(); lanes.len()]);
    for (_, row, bounds) in boxed.iter().filter(|(node, _, _)| board.is_step(*node)) {
        whole.take_box(bounds);
        if let Some(held) = held.get_mut(*row) {
            held.take_box(bounds);
        }
    }
    // The heading of a lane is as wide as the strip of a pool.
    let along = whole.bounds().map_or(0.0, |steps| (board.strip() + BESIDE - steps.x).max(0.0));
    let given = |lane: usize| board.lanes.get(lane).map_or((0.0, 0.0), |lane| turn(lane.size, is_vertical));
    let (mut from, mut starts, mut thick) = (0.0, Vec::new(), Vec::new());
    for (lane, steps) in lanes.iter().zip(&held) {
        let (across, far) = steps.bounds().map_or((0.0, 0.0), |steps| {
            let across = (BESIDE - steps.y).max(0.0);
            (across, across + steps.y + steps.height + BESIDE)
        });
        let thickness = given(*lane).1.max(far).max(board.lane());
        starts.push(from + across);
        thick.push((*lane, thickness));
        from += thickness;
    }
    let start = |row: usize| starts.get(row).copied().unwrap_or_default();
    let shapes = boxed.iter().map(|(node, row, bounds)| (*node, (along + bounds.x, start(*row) + bounds.y))).collect();
    let length = whole.bounds().map(|steps| lanes.iter().fold(along + steps.x + steps.width + AFTER, |length, lane| length.max(given(*lane).0)));
    Stack { pool, lanes: thick, shapes, length }
}

/// Puts the pool of `stack` at `corner`, with lanes `length` long and all that stands in them. Gives its box.
fn place(board: &mut Board<'_, '_>, stack: &Stack, corner: (f64, f64), length: f64) -> Bounds {
    let is_vertical = board.is_vertical(stack.pool);
    let (start, first) = turn(corner, is_vertical);
    let lanes = start + board.strip();
    let mut across = first;
    for (lane, thickness) in &stack.lanes {
        if let Some(spot) = board.lanes.get_mut(*lane) {
            spot.stand(&laid((lanes, across), (length, *thickness), is_vertical));
        }
        across += thickness;
    }
    for (node, (along, down)) in &stack.shapes {
        if let Some(spot) = board.nodes.get_mut(*node) {
            spot.corner = Some(turn((lanes + along, first + down), is_vertical));
        }
    }
    let bounds = laid((start, first), (lanes - start + length, across - first), is_vertical);
    if let Some(spot) = board.pools.get_mut(stack.pool) {
        spot.stand(&bounds);
    }
    bounds
}

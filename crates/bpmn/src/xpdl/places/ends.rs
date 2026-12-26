//! The ends of connectors that the file does not name, found by where their paths end.

use std::collections::HashSet;

use super::board::Board;
use super::boxes::distance;
use super::choose::flow_entry;
use super::glue;
use crate::limits::{MAX_NODES, MAX_PAGES};
use crate::model::Point;
use crate::raw::{Bounds, Owner, Sort};

/// How far a path may stop from the shape it ends on.
const NEAR: f64 = 5.0;

/// Finds the ends that message flows, associations and data associations do not name, and writes them into the connectors. Gives those that have one. When neither end is at a shape, the
/// connector stays as it is.
pub(super) fn find(board: &mut Board<'_, '_>) -> HashSet<usize> {
    let boxes = boxes(board);
    let mut found = HashSet::new();
    // A drawing of more shapes is refused, so their ends need no search.
    if boxes.iter().map(Vec::len).fold(0_usize, usize::saturating_add) > MAX_NODES {
        return found;
    }
    for at in 0..board.raw.flows.len() {
        let Some((from, to)) = look(board, &boxes, at) else { continue };
        let Some(flow) = board.raw.flows.get_mut(at) else { continue };
        for (end, owner) in flow.sources.first_mut().into_iter().zip([from]).chain(flow.target.as_mut().into_iter().zip([to])) {
            end.found = Some(owner);
        }
        found.insert(at);
    }
    found
}

/// The shapes that are drawn and have a place on each of the pages that may be drawn, with their boxes.
fn boxes(board: &Board<'_, '_>) -> Vec<Vec<(usize, Bounds)>> {
    let mut boxes = vec![Vec::new(); board.pages.len().min(MAX_PAGES)];
    for (at, spot) in board.nodes.iter().enumerate().filter(|(at, _)| board.is_drawn(*at)) {
        if let Some((boxes, bounds)) = spot.page.and_then(|page| boxes.get_mut(page)).zip(spot.bounds()) {
            boxes.push((at, bounds));
        }
    }
    boxes
}

/// What the connector at `at` starts and ends on, when the file does not name both and one of them is known.
fn look(board: &Board<'_, '_>, boxes: &[Vec<(usize, Bounds)>], at: usize) -> Option<(Owner, Owner)> {
    let flow = board.raw.flows.get(at).filter(|flow| !flow.is_left_out && !matches!(flow.sort, Sort::Sequence(_)))?;
    let (from, to) = (flow.sources.first()?.found, flow.target?.found);
    if from.is_some() && to.is_some() {
        return None;
    }
    let entry = flow_entry(&board.given.flows.get(at)?.entries, board.tool)?;
    let [first, .., last] = entry.points.as_slice() else { return None };
    let named = from.or(to).map(|end| glue::page(board, end));
    let page = board.page_of(entry.page, entry.page_name).or(named.flatten()).unwrap_or_default();
    // What the file names has to be on the page of the path.
    if named.is_some_and(|named| named != Some(page)) {
        return None;
    }
    let near = |point: Point| nearest(boxes.get(page)?, point).map(Owner::Node);
    let (from, to) = (from.or_else(|| near(*first)), to.or_else(|| near(*last)));
    (from.is_some() || to.is_some()).then_some((from.unwrap_or(Owner::Point), to.unwrap_or(Owner::Point)))
}

/// The shape whose box is nearest to `point`, when it is near. Of several as near, as those that hold the point are, the smallest.
fn nearest(boxes: &[(usize, Bounds)], point: Point) -> Option<usize> {
    let measured = boxes.iter().map(|(at, bounds)| (*at, distance(bounds, point), bounds.width * bounds.height)).filter(|(_, far, _)| *far <= NEAR);
    let least = measured.min_by(|one, other| one.1.total_cmp(&other.1).then(one.2.total_cmp(&other.2)));
    least.map(|(at, _, _)| at)
}

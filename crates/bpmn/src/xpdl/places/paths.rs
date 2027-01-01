//! The paths of the connectors.

use std::collections::HashSet;

use super::board::Board;
use super::boxes::{crossing, distance, holds, is_inside, middle};
use super::choose::flow_entry;
use super::glue;
use crate::model::Point;
use crate::notes::xpdl_class;
use crate::raw::{Bounds, Owner, RawEdge, Ref};
use crate::write::model::Look;
use crate::xpdl::given::FlowEntry;

/// How far from its shape a path may start or end to be that of its connector.
const NEAR: f64 = 20.0;

/// The editor that stores the bends of a path and not its ends.
const BENDS_ALONE: &str = "JaWE";

/// Lists every connector whose two ends are on one page with places, with the path the file gives it when that joins them. `by_path` are those whose ends their paths have shown.
pub(super) fn draw(board: &mut Board<'_, '_>, by_path: &HashSet<usize>) {
    for at in 0..board.raw.flows.len() {
        let Some(page) = glue::page_of_flow(board, at).filter(|page| board.is_placed.get(*page) == Some(&true)) else { continue };
        let Some(flow) = board.raw.flows.get(at) else { continue };
        let (id, ends) = (flow.id, [flow.sources.first().and_then(|end| end.found), flow.target.and_then(|end| end.found)]);
        let entry = board.given.flows.get(at).and_then(|given| flow_entry(&given.entries, board.tool));
        let is_free = ends.iter().flatten().any(|end| matches!(end, Owner::Point | Owner::Flow(_)));
        let boxes = ends.map(|end| end.and_then(|end| glue::bounds(board, end)));
        let points = entry.and_then(|entry| {
            let is_bends = entry.tool == Some(BENDS_ALONE) && entry.is_whole && !is_free && !entry.points.is_empty();
            match is_bends {
                true => between_borders(&entry.points, &boxes),
                false => is_kept(entry, &boxes, is_free).then(|| cut(&entry.points, &boxes)),
            }
        });
        if points.is_none() && !is_free && entry.is_some_and(|entry| !entry.points.is_empty() || !entry.is_whole) {
            board.raw.notes.add(xpdl_class::PATH_LEFT_OUT, id);
        }
        if by_path.contains(&at) {
            board.raw.notes.add(xpdl_class::END_BY_PATH, id);
        }
        let edge = RawEdge {
            id: "",
            of: Some(Ref { id: Some(id), found: Some(Owner::Flow(at)), attribute: "" }),
            from: None,
            to: None,
            points: points.unwrap_or_default(),
            is_whole: true,
            envelope: None,
            label: None,
            text_size: None,
            name: "".into(),
            look: Look::default(),
            settings: Vec::new(),
        };
        board.edges.push((page, edge));
    }
}

/// Whether the path of `entry` is that of a connector between `boxes`: it has two ends, every point of it is one, and it starts and ends near them. One with an end that is at no box, as
/// `is_free` says, has nothing else to be drawn by.
fn is_kept(entry: &FlowEntry<'_>, boxes: &[Option<Bounds>; 2], is_free: bool) -> bool {
    let [first, .., last] = entry.points.as_slice() else { return false };
    let is_near = |bounds: Option<Bounds>, point: Point| bounds.is_some_and(|bounds| distance(&bounds, point) <= NEAR);
    let [from, to] = *boxes;
    is_free || (entry.is_whole && is_near(from, *first) && is_near(to, *last))
}

/// The path through `bends`, which starts where the line from the middle of the first box to the first bend leaves it and ends on the last box in the same way; `None` with a box missing. A bend
/// in or on the box at its end is no bend of the path, and two at one place are one. With none left the path is empty, so that the connector is routed.
fn between_borders(bends: &[Point], boxes: &[Option<Bounds>; 2]) -> Option<Vec<Point>> {
    let [from, to] = *boxes;
    let (from, to) = (from?, to?);
    let held = bends.iter().take_while(|bend| holds(&from, **bend)).count();
    let mut bends: Vec<Point> = bends.get(held..).unwrap_or_default().to_vec();
    while bends.last().is_some_and(|bend| holds(&to, *bend)) {
        bends.pop();
    }
    bends.dedup();
    let (Some(first), Some(last)) = (bends.first().copied(), bends.last().copied()) else { return Some(Vec::new()) };
    let start = crossing(&from, middle(&from), first);
    let end = crossing(&to, middle(&to), last);
    Some([start].into_iter().chain(bends).chain([end]).collect())
}

/// `points` without what is inside the box at either end: the path starts and ends where it crosses the borders. It stays whole at a box that holds all of it, and when the boxes hold it
/// between them.
fn cut(points: &[Point], boxes: &[Option<Bounds>; 2]) -> Vec<Point> {
    let [from, to] = *boxes;
    let is_in = |bounds: Option<Bounds>, point: &Point| bounds.is_some_and(|bounds| is_inside(&bounds, *point));
    let but_all = |held: usize| if held < points.len() { held } else { 0 };
    let start = but_all(points.iter().take_while(|point| is_in(from, point)).count());
    let end = points.len().saturating_sub(but_all(points.iter().rev().take_while(|point| is_in(to, point)).count()));
    let Some(between) = points.get(start..end) else { return points.to_vec() };
    // The last point inside a box, and the next one, which is not.
    let border = |bounds: Option<Bounds>, inside: Option<usize>, outside: Option<usize>| {
        let (inside, outside) = (points.get(inside?)?, points.get(outside?)?);
        Some(crossing(&bounds?, *inside, *outside))
    };
    let first = border(from, start.checked_sub(1), Some(start));
    let last = border(to, Some(end), end.checked_sub(1));
    first.into_iter().chain(between.iter().copied()).chain(last).collect()
}

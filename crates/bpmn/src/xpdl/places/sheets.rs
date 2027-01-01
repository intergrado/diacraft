//! The pages, and which each element is on.

use std::collections::HashMap;
use std::sync::Arc;

use super::board::Board;
use super::boxes::overlap;
use super::spot::Spot;
use crate::geometry::Extent;
use crate::raw::Bounds;

/// Finds the pages, and the page of each pool, lane and shape. What is in a set has the page that it names itself, if any, until a block opens the set.
pub(super) fn find(board: &mut Board<'_, '_>) {
    name(board);
    let first = |spot: &Spot<'_>| own(board, spot).unwrap_or_default();
    let pools: Vec<usize> = board.pools.iter().map(first).collect();
    for (pool, page) in board.pools.iter_mut().zip(&pools) {
        pool.page = Some(*page);
    }
    for (spot, lane) in board.lanes.iter_mut().zip(&board.given.lanes) {
        spot.page = pools.get(lane.pool).copied();
    }
    let nodes: Vec<Option<usize>> = (0..board.nodes.len()).map(|at| page(board, at)).collect();
    for (node, page) in board.nodes.iter_mut().zip(nodes) {
        node.page = page;
    }
    part(board);
    board.mark_placed();
}

/// Names the pages: those the file lists, else one for each page that the entries used write out, else one without a name.
fn name(board: &mut Board<'_, '_>) {
    let given = board.given;
    for page in &given.pages {
        for name in [page.id, page.name.trim()] {
            board.named.entry(name).or_insert(board.pages.len());
        }
        board.pages.push(Arc::clone(&page.name));
    }
    if given.pages.is_empty() {
        let spots = board.pools.iter().chain(&board.lanes).chain(&board.nodes);
        for name in spots.filter_map(|spot| spot.entry?.page_name) {
            board.named.entry(name).or_insert_with(|| {
                board.pages.push(Arc::from(name));
                board.pages.len().saturating_sub(1)
            });
        }
    }
    if board.pages.is_empty() {
        board.pages.push(Arc::from(""));
    }
}

/// The page that `spot` names itself.
pub(super) fn own(board: &Board<'_, '_>, spot: &Spot<'_>) -> Option<usize> {
    let entry = spot.entry?;
    board.page_of(entry.page, entry.page_name)
}

/// The page of the shape at `node`: its own, else that of the pool it stands in, else the first.
fn page(board: &Board<'_, '_>, node: usize) -> Option<usize> {
    let own = own(board, board.nodes.get(node)?);
    if own.is_some() || board.given.nodes.get(node)?.set.is_some() {
        return own;
    }
    let process = || board.raw.nodes.get(node)?.inside.process;
    let showing = || board.showing.get(process()?).copied().flatten();
    let pool = board.home(node).map(|(pool, _)| pool).or_else(showing);
    Some(pool.and_then(|pool| board.pools.get(pool)?.page).unwrap_or_default())
}

/// Gives a page of its own to each process that no pool shows and that names no page, when its steps lie over those of one before it: two such processes were never drawn on one page.
///
/// Each is compared with those that stay, of which there are no more than the file may have processes.
fn part(board: &mut Board<'_, '_>) {
    let count = board.raw.processes.len();
    let (mut boxes, mut names_page) = (vec![Extent::default(); count], vec![false; count]);
    let mut loose = Vec::new();
    for (at, spot) in board.nodes.iter().enumerate() {
        let is_in_lane = board.home(at).is_some_and(|(pool, _)| board.is_framed(pool));
        let is_in_set = board.given.nodes.get(at).is_none_or(|node| node.set.is_some());
        let Some(process) = board.raw.nodes.get(at).and_then(|node| node.inside.process).filter(|_| !is_in_lane && !is_in_set) else { continue };
        if own(board, spot).is_some()
            && let Some(names_page) = names_page.get_mut(process)
        {
            *names_page = true;
        }
        loose.push((at, process));
        if board.is_step(at)
            && board.is_drawn(at)
            && let Some((extent, bounds)) = boxes.get_mut(process).zip(spot.bounds())
        {
            extent.take_box(&bounds);
        }
    }
    let mut standing: Vec<Bounds> = Vec::new();
    let mut moved = HashMap::new();
    for (process, (extent, names_page)) in boxes.iter().zip(names_page).enumerate() {
        let pool = board.showing.get(process).copied().flatten();
        let is_shown = pool.is_some_and(|pool| board.is_framed(pool) || board.pools.get(pool).is_some_and(|spot| own(board, spot).is_some()));
        let Some(bounds) = extent.bounds().filter(|_| !is_shown && !names_page) else { continue };
        if standing.iter().any(|other| overlap(other, &bounds)) {
            moved.insert(process, board.pages.len());
            let name = board.raw.processes.get(process).map_or_else(|| Arc::from(""), |process| Arc::clone(&process.name));
            board.pages.push(name);
        } else {
            standing.push(bounds);
        }
    }
    for (node, process) in loose {
        if let Some((spot, page)) = board.nodes.get_mut(node).zip(moved.get(&process)) {
            spot.page = Some(*page);
        }
    }
}

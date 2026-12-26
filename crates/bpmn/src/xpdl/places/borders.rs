//! The events on the borders of activities that the file gives no place.

use std::collections::HashMap;

use super::board::Board;
use super::boxes::middle;
use super::sheets::own;
use super::spot::Spot;
use crate::model::Kind;
use crate::raw::{Bounds, Origin, Owner};

/// The activity that the boundary event at `node` stands on, when it has no place of its own: one that is drawn on its page.
pub(super) fn host(board: &Board<'_, '_>, node: usize) -> Option<usize> {
    let host = named(board, node)?;
    let is_beside = board.nodes.get(host)?.page == board.nodes.get(node)?.page;
    (is_beside && board.is_drawn(host)).then_some(host)
}

/// The activity that the boundary event at `node` names, when it has no place of its own.
fn named(board: &Board<'_, '_>, node: usize) -> Option<usize> {
    let event = board.raw.nodes.get(node).filter(|event| event.origin == Origin::Boundary)?;
    if board.nodes.get(node)?.corner.is_some() {
        return None;
    }
    let Some(Owner::Node(host)) = event.refers?.found else { return None };
    matches!(board.raw.nodes.get(host)?.kind, Kind::Activity { .. }).then_some(host)
}

/// Puts each boundary event that has neither a place nor a page of its own on the page of its activity.
pub(super) fn follow(board: &mut Board<'_, '_>) {
    for node in 0..board.nodes.len() {
        if let Some(host) = named(board, node)
            && board.nodes.get(node).and_then(|event| own(board, event)).is_none()
            && let Some(page) = board.nodes.get(host).and_then(|host| host.page)
            && let Some(spot) = board.nodes.get_mut(node)
        {
            spot.page = Some(page);
        }
    }
}

/// Puts each boundary event without a place on the lower edge of its activity, when that has one: the first of them furthest to the left, all of them even about its middle.
pub(super) fn stand(board: &mut Board<'_, '_>) {
    let mut events: Vec<(usize, usize, Bounds)> = Vec::new();
    // How many stand on each activity, and how many of them have their place already.
    let mut counts: HashMap<usize, (u32, u32)> = HashMap::new();
    for node in (0..board.nodes.len()).filter(|node| board.is_drawn(*node) && board.is_on_placed_page(board.nodes.get(*node))) {
        let Some(host) = host(board, node) else { continue };
        let Some(bounds) = board.nodes.get(host).and_then(Spot::bounds) else { continue };
        events.push((node, host, bounds));
        let count = counts.entry(host).or_default();
        count.0 = count.0.saturating_add(1);
    }
    let gap = board.gap();
    for (node, host, bounds) in events {
        let Some((spot, (count, before))) = board.nodes.get_mut(node).zip(counts.get_mut(&host)) else { continue };
        let from_middle = f64::from(*before) - (f64::from(*count) - 1.0) / 2.0;
        *before = before.saturating_add(1);
        let (width, height) = spot.size;
        spot.corner = Some((middle(&bounds).0 + from_middle * gap - width / 2.0, bounds.y + bounds.height - height / 2.0));
    }
}

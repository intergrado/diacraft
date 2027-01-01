//! What the file hides.

use super::board::Board;
use super::choose::flow_entry;
use super::spot::Spot;
use crate::notes::xpdl_class;
use crate::raw::{Origin, Owner, Raw, Ref};
use crate::xpdl::pools::drop_frame;

/// Takes the frame off each pool that the file hides, and leaves out the lanes and the shapes it hides.
pub(super) fn leave_out(board: &mut Board<'_, '_>) {
    for (at, _) in board.pools.iter().enumerate().filter(|(_, pool)| pool.is_hidden()) {
        drop_frame(board.raw, board.given, at);
    }
    let mut has_hidden_lane = false;
    for (_, given) in board.lanes.iter().zip(&board.given.lanes).filter(|(spot, _)| spot.is_hidden()) {
        let lane = given.drawn.and_then(|drawn| board.raw.lanes.get_mut(drawn));
        let Some(lane) = lane.filter(|lane| !lane.is_left_out) else { continue };
        lane.is_left_out = true;
        has_hidden_lane = true;
        board.raw.notes.add(xpdl_class::NOT_SHOWN, lane.id);
    }
    if has_hidden_lane {
        let Raw { processes, lanes, .. } = &mut *board.raw;
        for process in processes {
            process.lanes.retain(|lane| lanes.get(*lane).is_some_and(|lane| !lane.is_left_out));
        }
    }
    for (node, spot) in board.raw.nodes.iter_mut().zip(&board.nodes) {
        node.is_left_out |= spot.is_hidden();
    }
}

/// Counts the hidden shapes, and leaves out the connectors that are hidden or end on something that is: a hidden connector is counted, one with a hidden end is not. What is in a set that is
/// not drawn is hidden with it.
pub(super) fn tell(board: &mut Board<'_, '_>) {
    let is_shown = |set: Option<usize>| set.is_none_or(|set| board.is_open.get(set) == Some(&true));
    for ((node, spot), given) in board.raw.nodes.iter().zip(&board.nodes).zip(&board.given.nodes) {
        if spot.is_hidden() && node.origin != Origin::DataStore && is_shown(given.set) {
            board.raw.notes.add(xpdl_class::NOT_SHOWN, node.id);
        }
    }
    let mut hidden = vec![false; board.raw.flows.len()];
    for ((hidden, flow), given) in hidden.iter_mut().zip(&board.raw.flows).zip(&board.given.flows).filter(|(_, given)| is_shown(given.set)) {
        if flow_entry(&given.entries, board.tool).is_some_and(|entry| !entry.is_visible) {
            *hidden = true;
            board.raw.notes.add(xpdl_class::NOT_SHOWN, flow.id);
        } else {
            *hidden = ends(flow.sources.first(), flow.target.as_ref()).any(|end| is_hidden(board, end));
        }
    }
    // An association may end on a transition or a message flow, and nothing ends on an association.
    let mut on_hidden = Vec::new();
    for (at, flow) in board.raw.flows.iter().enumerate() {
        let is_on_hidden = |end| matches!(end, Owner::Flow(to) if hidden.get(to) == Some(&true));
        if ends(flow.sources.first(), flow.target.as_ref()).any(is_on_hidden) {
            on_hidden.push(at);
        }
    }
    for at in on_hidden {
        if let Some(hidden) = hidden.get_mut(at) {
            *hidden = true;
        }
    }
    for (flow, hidden) in board.raw.flows.iter_mut().zip(hidden) {
        flow.is_left_out |= hidden;
    }
}

/// What the ends of a connector are at.
fn ends(source: Option<&Ref<'_>>, target: Option<&Ref<'_>>) -> impl Iterator<Item = Owner> {
    [source, target].map(|end| end.and_then(|end| end.found)).into_iter().flatten()
}

/// Whether the file hides the shape or the lane that `end` is.
fn is_hidden(board: &Board<'_, '_>, end: Owner) -> bool {
    let spot = match end {
        Owner::Node(at) => board.nodes.get(at),
        Owner::Lane(at) => board.leaves.get(at).and_then(|at| board.lanes.get(*at)),
        _ => None,
    };
    spot.is_some_and(Spot::is_hidden)
}

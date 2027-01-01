//! The data symbols that no one placed, and the lines to them.

use super::board::Board;
use super::choose::flow_entry;
use crate::notes::xpdl_class;
use crate::raw::{Origin, Owner, RawNode, Sort};

/// Leaves out each data input and output without a name whose place is the corner of the page: the program that writes them for the data stores of its steps does not draw them. A line that ends
/// at one is drawn when its path says where that end is, and is left out else.
pub(super) fn leave_out(board: &mut Board<'_, '_>) {
    let is_unplaced: Vec<bool> = board
        .raw
        .nodes
        .iter()
        .zip(&board.nodes)
        .map(|(node, spot)| no_one_placed(node) && spot.written == Some((0.0, 0.0)) && !spot.is_hidden())
        .collect();
    for (node, _) in board.raw.nodes.iter_mut().zip(&is_unplaced).filter(|(_, is_unplaced)| **is_unplaced) {
        node.is_left_out = true;
        board.raw.notes.add(xpdl_class::DATA_NOT_PLACED, node.id);
    }
    for (flow, given) in board.raw.flows.iter_mut().zip(&board.given.flows) {
        if flow.is_left_out || matches!(flow.sort, Sort::Sequence(_) | Sort::Message) {
            continue;
        }
        let entry = flow_entry(&given.entries, board.tool);
        // A hidden line is counted as one, later.
        if entry.is_some_and(|entry| !entry.is_visible) {
            continue;
        }
        let at_one = |end: Option<Owner>| matches!(end, Some(Owner::Node(at)) if is_unplaced.get(at) == Some(&true));
        let [from, to] = [flow.sources.first().and_then(|end| end.found), flow.target.and_then(|end| end.found)];
        if !at_one(from) && !at_one(to) {
            continue;
        }
        // The path says where the end is, when the other end is at something.
        let has_path = entry.is_some_and(|entry| entry.points.len() >= 2);
        if !has_path || (at_one(from) && at_one(to)) {
            flow.is_left_out = true;
            board.raw.notes.add(xpdl_class::LINE_NOT_PLACED, flow.id);
            continue;
        }
        for end in flow.sources.iter_mut().take(1).chain(flow.target.as_mut()) {
            if at_one(end.found) {
                end.found = Some(Owner::Point);
            }
        }
    }
}

/// Whether `node` is a data input or output that says no name.
fn no_one_placed(node: &RawNode<'_>) -> bool {
    node.origin == Origin::ProcessData && node.name.trim().is_empty()
}

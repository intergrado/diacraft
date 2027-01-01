//! Who takes the errors that end events throw.

use super::lists::Lists;
use crate::ids::{NodeId, Position as _};
use crate::model::{Kind, Model, Trigger};
use crate::tally;

/// Marks the error events on the edge of a sub-process that an error end event inside makes happen: for each error, those of the nearest sub-process
/// around it that has one.
pub(super) fn caught(model: &Model, boundaries: &Lists<NodeId>) -> Vec<bool> {
    let count = model.nodes.len();
    let (mut caught, mut passed) = (vec![false; count], vec![false; count]);
    for (_, node) in model.each_node().filter(|(_, node)| node.kind == Kind::End(Trigger::Error)) {
        tally::step();
        let mut around = node.parent;
        // A sub-process that an error came through before has had its turn, and so have those around it.
        while let Some(parent) = around.filter(|parent| !passed.get(parent.at()).copied().unwrap_or(true)) {
            if let Some(mark) = passed.get_mut(parent.at()) {
                *mark = true;
            }
            let is_caught = mark_errors(model, boundaries.of(parent.at()), &mut caught);
            around = if is_caught { None } else { model.node(parent).and_then(|node| node.parent) };
        }
    }
    caught
}

/// Marks the error events among `events`, and says whether there is one.
fn mark_errors(model: &Model, events: &[NodeId], caught: &mut [bool]) -> bool {
    let mut is_caught = false;
    for id in events {
        tally::step();
        let is_error = model.node(*id).is_some_and(|node| matches!(node.kind, Kind::Boundary { trigger: Trigger::Error, .. }));
        if let Some(mark) = caught.get_mut(id.at()).filter(|_| is_error) {
            *mark = true;
            is_caught = true;
        }
    }
    is_caught
}

//! Which sub-processes a diagram draws as expanded ones.

use std::collections::HashSet;
use std::iter::successors;

use crate::limits::MAX_SUB_PROCESS_DEPTH;
use crate::raw::{Owner, RawDiagram, RawShape};
use crate::resolve::Model;

/// The sub-processes that hold, at any depth, an element whose shape stands on one diagram. A sub-process is expanded there when its shape says so or when it is one of these.
pub(super) struct Expanded {
    holding: HashSet<usize>,
}

impl Expanded {
    /// What the shapes of `diagram` make expanded. A line is none of it, for a data association stands in the element of its activity, and an event attached to a sub-process is not one of its
    /// steps, though some files put it in.
    pub(super) fn by(diagram: &RawDiagram<'_>, model: &Model<'_>) -> Expanded {
        let parent = |at: usize| model.raw.nodes.get(at).and_then(|node| node.inside.parent);
        let mut holding = HashSet::new();
        let owners = diagram.shapes.iter().filter_map(|shape| model.raw.owner(shape.of.as_ref()?));
        for at in owners.filter_map(|owner| if let Owner::Node(at) = owner { Some(at) } else { None }) {
            let attached_to = model.attached.get(at).copied().flatten();
            for holder in successors(parent(at), |holder| parent(*holder)).take(MAX_SUB_PROCESS_DEPTH) {
                // Once one is noted, all round it are.
                if attached_to != Some(holder) && !holding.insert(holder) {
                    break;
                }
            }
        }
        Expanded { holding }
    }

    /// Whether the activity at `at`, whose shape is `shape`, is drawn expanded.
    pub(super) fn is(&self, at: usize, shape: &RawShape<'_>) -> bool {
        shape.is_expanded || self.holding.contains(&at)
    }
}

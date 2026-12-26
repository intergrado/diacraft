//! What an instance of a master is made of, as far as it says which of its shapes a formula of the master reads.

use diacraft_doc::{MAX_SHAPE_DEPTH, Shape, ShapeRef};

use crate::eval::Evaluator;

/// What an instance of a master is made of, as far as it says which of its shapes a formula of the master reads (`Resolver::rebind`): its shapes in the order of a walk of the page, each with the shape
/// of the master it stands for. **Two instances of one structure have their members in the same places for the same shapes of the master**, whatever their cells, names and `ID`s are.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Structure {
    /// How deep the instance is on the page: no shape is named deeper than [`MAX_SHAPE_DEPTH`].
    depth: usize,
    nodes: Vec<Node>,
}

/// One shape of an instance.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Node {
    /// How deep the shape is in the instance, which is 0 deep itself.
    depth: usize,
    del: bool,
    master: Option<u32>,
    stands_for: Option<u32>,
}

impl Structure {
    /// The structure of the instance at `at`. A member with a master of its own is another instance, and what is under it is not looked at: nothing there stands for a shape of this one's master.
    /// Each shape is a step; `None` when the steps ran out, or no shape is at `at`.
    pub(super) fn of(ev: &mut Evaluator<'_, '_>, at: &ShapeRef) -> Option<Structure> {
        let mut nodes: Vec<Node> = Vec::new();
        let mut stack: Vec<(usize, &Shape)> = vec![(0, &**ev.res.shape(at)?)];
        while let Some((depth, shape)) = stack.pop() {
            if !ev.steps(1) {
                return None;
            }
            nodes.push(Node { depth, del: shape.del, master: shape.master, stands_for: shape.master_shape });
            if (depth == 0 || shape.master.is_none()) && at.path.len().saturating_add(depth) < MAX_SHAPE_DEPTH {
                let from = stack.len();
                stack.extend(shape.children.iter().map(|member| (depth.saturating_add(1), &**member)));
                if let Some(added) = stack.get_mut(from..) {
                    added.reverse();
                }
            }
        }
        Some(Structure { depth: at.path.len(), nodes })
    }

    /// How many shapes the structure holds.
    pub(super) fn len(&self) -> usize {
        self.nodes.len()
    }

    /// The path of each shape below the instance, in the order of a walk of the page: the instance's own is empty. Each is made when it is asked for, since a path may be 200 numbers long.
    pub(super) fn paths(&self) -> impl Iterator<Item = Vec<u32>> + '_ {
        let mut path: Vec<u32> = Vec::new();
        self.nodes.iter().map(move |node| {
            if path.len() < node.depth {
                path.push(0);
            } else {
                path.truncate(node.depth);
                if let Some(last) = path.last_mut() {
                    *last = last.saturating_add(1);
                }
            }
            path.clone()
        })
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/propagate/index/structure/tests.rs"]
mod tests;

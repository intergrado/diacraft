//! The counts of one XML tree.

use diacraft_opc::xml::{El, Node};

use super::{string_bytes, tree_bytes};

/// The figures of one XML tree that [`XmlMetrics`](crate::read::unheld::xml_metrics::XmlMetrics) keeps the largest of: a pure function of the tree, so that they can be taken on another thread than the read's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TreeFigures {
    pub items: usize,
    pub depth: usize,
    pub attr_bytes: usize,
    /// The bytes the tree holds ([`tree_bytes`]).
    pub bytes: u64,
}

impl TreeFigures {
    /// The figures of the tree `root`: its items as `opc` counts them, its depth and its longest attribute, and the bytes it holds. No recursion.
    pub(crate) fn of(root: &El) -> TreeFigures {
        let (mut items, mut deepest, mut longest) = (0usize, 0usize, 0usize);
        let mut stack: Vec<(&El, usize)> = vec![(root, 1)];
        while let Some((el, depth)) = stack.pop() {
            items = items.saturating_add(1);
            deepest = deepest.max(depth);
            for (k, v) in &el.attrs {
                items = items.saturating_add(1);
                longest = longest.max(k.len()).max(v.len());
            }
            for node in &el.children {
                match node {
                    Node::El(child) => stack.push((child, depth + 1)),
                    _ => items = items.saturating_add(1),
                }
            }
        }
        TreeFigures { items, depth: deepest, attr_bytes: longest, bytes: tree_bytes(root) }
    }

    /// The figures of a node by itself: those of its tree when it is an element, and otherwise one item, at no depth of its own, that holds its strings.
    pub(crate) fn of_node(node: &Node) -> TreeFigures {
        match node {
            Node::El(el) => TreeFigures::of(el),
            other => {
                let bytes = (std::mem::size_of::<Node>() as u64).saturating_add(string_bytes(other));
                TreeFigures { items: 1, depth: 0, attr_bytes: 0, bytes }
            }
        }
    }
}

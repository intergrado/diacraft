//! The data as a tree of nodes that know their namespace, so that nothing after the read looks up a prefix again.

mod builder;
mod element;

pub(crate) use builder::{Builder, Built};
pub(crate) use element::Element;

use diacraft_doc::RawNode;

/// A node of the tree.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Node {
    Element(Element),
    /// Text, a comment or a processing instruction.
    Other(RawNode),
}

/// The elements among `nodes`.
pub(crate) fn elements(nodes: &[Node]) -> impl DoubleEndedIterator<Item = &Element> {
    nodes.iter().filter_map(|node| match node {
        Node::Element(el) => Some(el),
        Node::Other(_) => None,
    })
}

/// `nodes` as the document model holds them. The tree is no deeper than the limit of the read.
pub(crate) fn raw(nodes: impl IntoIterator<Item = Node>) -> Vec<RawNode> {
    nodes
        .into_iter()
        .map(|node| match node {
            Node::Element(el) => RawNode::Element(el.into_raw()),
            Node::Other(node) => node,
        })
        .collect()
}

/// Whether `node` is text of nothing but the blanks XML allows between elements.
pub(crate) fn is_blank(node: &Node) -> bool {
    matches!(node, Node::Other(node) if is_blank_raw(node))
}

/// [`is_blank`] for a node as the document model holds it.
pub(crate) fn is_blank_raw(node: &RawNode) -> bool {
    matches!(node, RawNode::Text(text) if crate::number::trimmed(text).is_empty())
}

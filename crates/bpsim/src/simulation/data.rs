//! The `BPSimData` around the scenarios.

use diacraft_doc::RawNode;

use super::Scenario;
use crate::names::{BPSIM_URN, DATA, PREFIX};
use crate::tree::{Element, Node};

/// The `BPSimData` without its scenarios.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Data {
    pub(crate) shell: Element,
    /// What stands after the last scenario.
    pub(crate) trail: Vec<Node>,
    /// Whether DiaCraft's prefix stands for DiaCraft's namespace in it.
    pub(crate) own_bound: bool,
    /// Another `BPSimData` that could be read stands after it. It would be read in its place if this one went.
    pub(crate) hides_another: bool,
}

impl Data {
    /// An empty one, which declares its prefix. It stands in the drawing's `Data`, where `own` is DiaCraft's prefix.
    pub(crate) fn made(own: &str) -> Data {
        let declaration = format!("xmlns:{PREFIX}");
        Data { shell: Element::new(PREFIX, DATA, &[(&declaration, BPSIM_URN)]), trail: Vec::new(), own_bound: own != PREFIX, hides_another: false }
    }

    /// The element with its scenarios.
    pub(super) fn into_node(self, scenarios: Vec<Scenario>) -> RawNode {
        let mut children = Vec::new();
        for mut scenario in scenarios {
            children.append(&mut scenario.lead);
            children.push(Node::Element(scenario.into_element()));
        }
        children.extend(self.trail);
        RawNode::Element(Element { children, ..self.shell }.into_raw())
    }
}

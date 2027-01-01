//! How large an entry is, and whether a setting of it is past a limit of one.

use diacraft_bpmn::KEEP_LIMITS;
use diacraft_bpmn::model::{Measure, measure};
use diacraft_doc::{RawElement, RawNode, local_name};

use super::super::entry;

/// The bytes and the items of something toward the limits of all entries of a drawing.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Weight {
    bytes: usize,
    items: usize,
}

impl Weight {
    pub(super) fn plus(self, more: Weight) -> Weight {
        Weight { bytes: self.bytes.saturating_add(more.bytes), items: self.items.saturating_add(more.items) }
    }

    /// Whether this is within the limits of all entries.
    pub(super) fn fits(self) -> bool {
        self.bytes <= KEEP_LIMITS.bytes && self.items <= KEEP_LIMITS.items
    }

    fn take(&mut self, bytes: usize) {
        self.bytes = self.bytes.saturating_add(bytes);
        self.items = self.items.saturating_add(1);
    }

    /// Takes the attributes of `el`, its declarations of namespaces left out.
    fn take_attributes(&mut self, el: &RawElement) {
        for (name, value) in el.attrs.iter().filter(|(name, _)| !is_declaration(name)) {
            self.take(name.len().saturating_add(value.len()));
        }
    }
}

/// Whether a setting of `entry`, which stands in the elements `around`, is past a limit of one setting.
pub(super) fn is_too_large(entry: &RawElement, around: &[&RawElement]) -> bool {
    entry::read(entry, around).parts.iter().any(|part| {
        let attributes = part.attributes.iter().filter(|(name, _)| !is_declaration(name));
        let attributes = attributes.map(|(name, value)| Measure::of_attribute(name, value, &KEEP_LIMITS));
        let content = part.content.iter().map(|node| measure(node, &KEEP_LIMITS));
        attributes.chain(content).any(|size| size.is_err())
    })
}

/// What `entry` holds: every name, value and text in it but the declarations, and but the entry itself, its parts and the two boxes of a part, which are no setting.
pub(super) fn weight(entry: &RawElement) -> Weight {
    let mut weight = Weight::default();
    let mut open: Vec<&RawNode> = Vec::new();
    for node in &entry.children {
        let RawNode::Element(part) = node else {
            open.push(node);
            continue;
        };
        if local_name(&part.name) != "part" {
            open.push(node);
            continue;
        }
        for held in &part.children {
            match held {
                RawNode::Element(el) if local_name(&el.name) == "attributes" => weight.take_attributes(el),
                RawNode::Element(el) if local_name(&el.name) == "content" => open.extend(&el.children),
                other => open.push(other),
            }
        }
    }
    // The walk keeps its own stack: a hostile entry may be deep.
    while let Some(node) = open.pop() {
        match node {
            RawNode::Element(el) => {
                weight.take(el.name.len());
                weight.take_attributes(el);
                open.extend(&el.children);
            }
            RawNode::Text(text) | RawNode::Comment(text) => weight.take(text.len()),
            RawNode::Pi { target, data } => weight.take(target.len().saturating_add(data.len())),
        }
    }
    weight
}

fn is_declaration(name: &str) -> bool {
    name == "xmlns" || name.starts_with("xmlns:")
}

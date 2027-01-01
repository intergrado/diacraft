//! An element of the tree.

use std::sync::Arc;

use diacraft_doc::{RawAttrs, RawElement, local_name};

use super::{Node, elements, is_blank, raw};
use crate::names::{Space, prefix, prefixed};

/// An element with its name as written, its namespace, its attributes (declarations among them) and everything in it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Element {
    pub(crate) name: Arc<str>,
    pub(crate) space: Space,
    /// It is an expression that is no selection DiaCraft reads: it has another form, or a prefix in it does not stand for BPSim where it stands.
    pub(crate) unread: bool,
    pub(crate) attrs: RawAttrs,
    pub(crate) children: Vec<Node>,
}

impl Element {
    /// A new element of BPSim. `prefix` is its parent's, which stands for BPSim where the parent is.
    pub(crate) fn new(prefix: &str, local: &str, attrs: &[(&str, &str)]) -> Element {
        Element {
            name: Arc::from(prefixed(prefix, local)),
            space: Space::Bpsim,
            unread: false,
            attrs: RawAttrs::from_pairs(attrs.iter().copied()),
            children: Vec::new(),
        }
    }

    /// This element with `child` as its last.
    pub(crate) fn with(mut self, child: Element) -> Element {
        self.children.push(Node::Element(child));
        self
    }

    pub(crate) fn local(&self) -> &str {
        local_name(&self.name)
    }

    pub(crate) fn prefix(&self) -> &str {
        prefix(&self.name)
    }

    /// Whether it is BPSim's element `local`.
    pub(crate) fn is(&self, local: &str) -> bool {
        self.space == Space::Bpsim && self.local() == local
    }

    /// The elements directly in it.
    pub(crate) fn elements(&self) -> impl DoubleEndedIterator<Item = &Element> {
        elements(&self.children)
    }

    /// The elements directly in it, to change them.
    pub(crate) fn elements_mut(&mut self) -> impl Iterator<Item = &mut Element> {
        self.children.iter_mut().filter_map(|node| match node {
            Node::Element(el) => Some(el),
            Node::Other(_) => None,
        })
    }

    /// The attribute called `name`, without blanks at its ends.
    pub(crate) fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name).map(crate::number::trimmed)
    }

    /// Gives the attribute `name` this value, at its place or after the others. → whether that changed anything.
    pub(crate) fn set_attr(&mut self, name: &str, value: &str) -> bool {
        match self.attrs.get(name) {
            Some(old) if old == value => return false,
            Some(_) => self.attrs = RawAttrs::from_pairs(self.attrs.iter().map(|(known, old)| (known, if known == name { value } else { old }))),
            None => self.attrs.push(name, value),
        }
        true
    }

    /// Takes the attribute `name` out. → whether it was there.
    pub(crate) fn remove_attr(&mut self, name: &str) -> bool {
        let there = self.attrs.get(name).is_some();
        if there {
            self.attrs = RawAttrs::from_pairs(self.attrs.iter().filter(|(known, _)| *known != name));
        }
        there
    }

    /// Whether nothing stands in it but blanks.
    pub(crate) fn is_empty(&self) -> bool {
        self.children.iter().all(is_blank)
    }

    /// How many elements it is, itself among them.
    pub(crate) fn count(&self) -> usize {
        let mut count = 0_usize;
        let mut open = vec![self];
        while let Some(el) = open.pop() {
            count = count.saturating_add(1);
            open.extend(el.elements());
        }
        count
    }

    /// The element as the document model holds it.
    pub(crate) fn into_raw(self) -> RawElement {
        RawElement { name: self.name, attrs: self.attrs, children: raw(self.children) }
    }
}

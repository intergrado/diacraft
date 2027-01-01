//! How large a setting is, found without a copy of it.

use diacraft_container::xml::{El, Node};

use crate::limits::KeepLimits;
use crate::names::declared;

/// How large a setting is. The declarations of namespaces in it count for nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Measure {
    /// The bytes of its names, its values and its texts, in UTF-8.
    pub bytes: usize,
    /// Its elements, attributes, texts, comments and instructions.
    pub items: usize,
    /// How many elements stand one inside the next, its own counted.
    pub depth: usize,
}

/// The limit that a setting passes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Past {
    Bytes,
    Items,
    Depth,
}

impl Measure {
    /// The size of an attribute that is a setting by itself.
    ///
    /// # Errors
    /// The limit it passes.
    pub fn of_attribute(name: &str, value: &str, limits: &KeepLimits) -> Result<Measure, Past> {
        let mut measure = Measure::default();
        measure.take(name.len().saturating_add(value.len()), limits)?;
        Ok(measure)
    }

    /// The size of this and `more`, `None` when it is more than all settings may have together.
    #[must_use]
    pub fn with(self, more: Measure, limits: &KeepLimits) -> Option<Measure> {
        let (bytes, items) = (self.bytes.saturating_add(more.bytes), self.items.saturating_add(more.items));
        (bytes <= limits.bytes && items <= limits.items).then_some(Measure { bytes, items, depth: self.depth.max(more.depth) })
    }

    /// Adds an item of `bytes` bytes.
    fn take(&mut self, bytes: usize, limits: &KeepLimits) -> Result<(), Past> {
        self.items = self.items.saturating_add(1);
        self.bytes = self.bytes.saturating_add(bytes);
        if self.items > limits.items_each {
            return Err(Past::Items);
        }
        if self.bytes > limits.bytes_each { Err(Past::Bytes) } else { Ok(()) }
    }

    /// Adds `node`, which stands in `depth` elements. An element past the depth is not looked into, which bounds the walk.
    fn add(&mut self, node: &Node, depth: usize, limits: &KeepLimits) -> Result<(), Past> {
        match node {
            Node::El(el) => self.add_element(el, depth.saturating_add(1), limits),
            Node::Text(text) | Node::CData(text) | Node::Comment(text) => self.take(text.len(), limits),
            Node::Pi { target, data } => self.take(target.len().saturating_add(data.len()), limits),
        }
    }

    fn add_element(&mut self, el: &El, depth: usize, limits: &KeepLimits) -> Result<(), Past> {
        if depth > limits.depth {
            return Err(Past::Depth);
        }
        self.depth = self.depth.max(depth);
        self.take(el.name.len(), limits)?;
        for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
            self.take(name.len().saturating_add(value.len()), limits)?;
        }
        el.children.iter().try_for_each(|child| self.add(child, depth, limits))
    }
}

/// How large the element `el` is, as [`measure`] says it of a setting.
pub(crate) fn measure_element(el: &El, limits: &KeepLimits) -> Result<Measure, Past> {
    let mut measure = Measure::default();
    measure.add_element(el, 1, limits)?;
    Ok(measure)
}

/// How large the setting `node` is.
///
/// # Errors
/// The first of the limits of one setting that it passes. The walk stops there, so a hostile setting costs no more than one at the limit.
pub fn measure(node: &Node, limits: &KeepLimits) -> Result<Measure, Past> {
    let mut measure = Measure::default();
    measure.add(node, 0, limits)?;
    Ok(measure)
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/bpmn/src/model/settings/size/kani_proofs.rs"]
mod kani_proofs;

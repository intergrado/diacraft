//! The namespaces of a file's XML: which of them an element is in, whatever prefix the file gives it.
//!
//! Every prefix has its own stack of the declarations in scope, so a look-up is one step however many there are, and the declarations themselves are capped, for an element and for the file.

mod foreign;
mod space;
mod survey;

pub use foreign::is_foreign_element;

use std::collections::HashMap;

use diacraft_container::xml::El;
pub(crate) use foreign::{Colored, FILL, Holder, LINE, TEXT, color, holds_settings, is_extension, is_foreign};
pub(crate) use space::{BOUNDS, COLOR, DIAGRAM, MODEL, OWN, POINTS, Space, XML};
pub(crate) use survey::{INSTANCE, Survey};

/// The declarations in scope where a walk of the tree stands.
#[derive(Default)]
pub(crate) struct Names<'a> {
    /// What each prefix stands for, the innermost declaration last. The empty prefix is the default namespace.
    bound: HashMap<&'a str, Vec<&'a str>>,
    /// How many steps the look-ups and the declarations took.
    pub(crate) steps: u64,
}

impl<'a> Names<'a> {
    /// Takes the declarations of `el` into scope, until [`Names::leave`]. → how many it holds.
    pub(crate) fn enter(&mut self, el: &'a El) -> usize {
        self.declare(&el.attrs)
    }

    /// Takes the declarations among `attributes` into scope. → how many there are.
    pub(crate) fn declare(&mut self, attributes: &'a [(String, String)]) -> usize {
        let mut count = 0_usize;
        for (name, uri) in attributes {
            if let Some(prefix) = declared(name) {
                self.bound.entry(prefix).or_default().push(uri);
                count = count.saturating_add(1);
            }
        }
        self.steps = self.steps.saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
        count
    }

    /// Takes the declarations of `el` out of scope again.
    pub(crate) fn leave(&mut self, el: &'a El) {
        for prefix in el.attrs.iter().filter_map(|(name, _)| declared(name)) {
            if let Some(stack) = self.bound.get_mut(prefix) {
                stack.pop();
            }
        }
    }

    /// Takes one declaration into scope, until [`Names::unbind`].
    pub(crate) fn bind(&mut self, prefix: &'a str, uri: &'a str) {
        self.bound.entry(prefix).or_default().push(uri);
    }

    /// Takes the innermost declaration of `prefix` out of scope again.
    pub(crate) fn unbind(&mut self, prefix: &str) {
        if let Some(stack) = self.bound.get_mut(prefix) {
            stack.pop();
        }
    }

    /// The namespace `prefix` stands for here.
    pub(crate) fn binding(&mut self, prefix: &str) -> Option<&'a str> {
        self.steps = self.steps.saturating_add(1);
        self.bound.get(prefix)?.last().copied()
    }

    /// The id that the reference `value` names in the file whose own elements are in the namespace `target`: the whole of it, or what is after a prefix that stands for that
    /// namespace. `None` for a reference to another file's element.
    pub(crate) fn reference(&mut self, value: &'a str, target: Option<&'a str>) -> Option<&'a str> {
        let value = value.trim();
        let id = match value.split_once(':') {
            Some((prefix, local)) => {
                let space = self.binding(prefix);
                (space.is_some() && space == target).then_some(local)
            }
            None => Some(value),
        };
        id.filter(|id| !id.is_empty())
    }

    /// The namespace and the local name of `name`, an attribute's or an element's. An empty namespace is none, which an attribute without a prefix has whatever the default is. `None` for a
    /// prefix that stands for nothing.
    pub(crate) fn expand<'n>(&mut self, name: &'n str, is_attribute: bool) -> Option<(&'a str, &'n str)> {
        match name.split_once(':') {
            Some(("xml", local)) => Some((XML, local)),
            Some((prefix, local)) => self.binding(prefix).map(|uri| (uri, local)),
            None if is_attribute => Some(("", name)),
            None => Some((self.binding("").unwrap_or_default(), name)),
        }
    }

    /// The namespace of the element `el`, whose own declarations are in scope.
    pub(crate) fn space(&mut self, el: &El) -> Space {
        self.space_of(el.prefix())
    }

    /// The namespace that `prefix` stands for here.
    pub(crate) fn space_of(&mut self, prefix: &str) -> Space {
        self.binding(prefix).map_or(Space::Foreign, Space::of)
    }
}

/// The prefix an attribute declares, when it is a declaration.
pub(crate) fn declared(attribute: &str) -> Option<&str> {
    if attribute == "xmlns" { Some("") } else { attribute.strip_prefix("xmlns:") }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpmn/src/names/tests.rs"]
mod tests;

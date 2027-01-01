//! What other programs have is taken out of a part of an entry: their attributes and elements, and theirs inside the technical details.

use diacraft_container::xml::{El, Node};

use super::Part;

/// The element of the model that holds the elements of other programs, as a kept detail writes it.
pub const DETAIL_EXTENSIONS: &str = "bpmn:extensionElements";

impl Part {
    /// This part without what other programs have in it.
    #[must_use]
    pub fn without_settings(mut self) -> Part {
        self.attributes.clear();
        self.content.clear();
        if let Some(details) = &mut self.details {
            strip_settings(details);
        }
        self
    }
}

/// Takes what other programs have out of `details`, the element called `details` of a part, or an element of the model in it. What a person wrote among the words of a note stays, and so does
/// every declaration.
pub fn strip_settings(details: &mut El) {
    let mut open: Vec<&mut El> = vec![details];
    while let Some(el) = open.pop() {
        el.attrs.retain(|(name, _)| !is_of_another_program(name));
        el.children.retain(|node| !matches!(node, Node::El(child) if child.name == DETAIL_EXTENSIONS));
        // Inside what is no element of the model is the text of a value, which stays as it is.
        let inner = el.children.iter_mut().filter_map(|node| if let Node::El(child) = node { Some(child) } else { None });
        open.extend(inner.filter(|child| child.name.starts_with("bpmn:")));
    }
}

/// Whether the attribute `name` of an element of a detail is another program's: it has a prefix that no standard has given it.
pub fn is_of_another_program(name: &str) -> bool {
    name.split_once(':').is_some_and(|(prefix, _)| !matches!(prefix, "xmlns" | "xsi" | "xml"))
}

/// Whether the child `el` of an element of a detail holds what other programs keep.
pub(super) fn is_extensions(el: &El) -> bool {
    el.name == DETAIL_EXTENSIONS
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/model/settings/strip/tests.rs"]
mod tests;

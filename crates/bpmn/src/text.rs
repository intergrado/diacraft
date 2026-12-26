//! The text an element holds, read no further than the limit.

use std::sync::Arc;

use diacraft_container::xml::{El, Node};

use crate::limits::MAX_TEXT_CHARS;
use crate::names::{Names, Space};

/// A text being gathered: the characters it may still take, and whether something was left out.
pub(crate) struct Gathered {
    text: String,
    left: usize,
    pub(crate) is_cut: bool,
}

impl Gathered {
    pub(crate) fn new() -> Gathered {
        Gathered { text: String::new(), left: MAX_TEXT_CHARS, is_cut: false }
    }

    pub(crate) fn push(&mut self, more: &str) {
        if self.is_cut {
            return;
        }
        match more.char_indices().nth(self.left) {
            Some((end, _)) => {
                self.text.push_str(more.get(..end).unwrap_or_default());
                self.is_cut = true;
                self.left = 0;
            }
            None => {
                self.text.push_str(more);
                self.left = self.left.saturating_sub(more.chars().count());
            }
        }
    }

    /// Adds the text of `el` and of the elements in it, in order, leaving out the extension element of the model. The tree is no deeper than the XML reader's limit.
    pub(crate) fn push_text_of<'a>(&mut self, el: &'a El, names: &mut Names<'a>) {
        el.children.iter().for_each(|child| self.push_text_in(child, names));
    }

    /// [`push_text_of`](Gathered::push_text_of), for an expression, without the notes that stand on it.
    pub(crate) fn push_text_beside_notes<'a>(&mut self, el: &'a El, names: &mut Names<'a>) {
        for child in &el.children {
            if !is_note(child, names) {
                self.push_text_in(child, names);
            }
        }
    }

    fn push_text_in<'a>(&mut self, node: &'a Node, names: &mut Names<'a>) {
        match node {
            // Nothing is gathered past the limit, so no element is walked for it.
            _ if self.is_cut => {}
            Node::Text(text) | Node::CData(text) => self.push(text),
            Node::El(inner) => {
                names.enter(inner);
                if !is_extension_of_model(inner, names) {
                    self.push_text_of(inner, names);
                }
                names.leave(inner);
            }
            Node::Comment(_) | Node::Pi { .. } => {}
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Whether all that is gathered is white space, so that it says nothing.
    pub(crate) fn is_blank(&self) -> bool {
        self.text.trim().is_empty()
    }

    pub(crate) fn finish(self) -> Arc<str> {
        Arc::from(self.text)
    }
}

/// Whether `el` holds text that is more than white space, leaving out the extension element of the model.
pub(crate) fn says_something<'a>(el: &'a El, names: &mut Names<'a>) -> bool {
    el.children.iter().any(|child| is_said_in(child, names))
}

/// [`says_something`], for an expression, without the notes that stand on it.
pub(crate) fn says_something_beside_notes<'a>(el: &'a El, names: &mut Names<'a>) -> bool {
    el.children.iter().any(|child| !is_note(child, names) && is_said_in(child, names))
}

fn is_said_in<'a>(node: &'a Node, names: &mut Names<'a>) -> bool {
    match node {
        Node::Text(text) | Node::CData(text) => !text.trim().is_empty(),
        Node::El(inner) => {
            names.enter(inner);
            let says = !is_extension_of_model(inner, names) && says_something(inner, names);
            names.leave(inner);
            says
        }
        Node::Comment(_) | Node::Pi { .. } => false,
    }
}

/// Whether `el` is the model's `extensionElements`, which holds the settings of other programs.
fn is_extension_of_model(el: &El, names: &mut Names<'_>) -> bool {
    el.local() == "extensionElements" && names.space(el) == Space::Model
}

/// Whether `node` is the model's `documentation`, a note on the element that holds it.
fn is_note<'a>(node: &'a Node, names: &mut Names<'a>) -> bool {
    let Node::El(el) = node else { return false };
    names.enter(el);
    let is_note = el.local() == "documentation" && names.space(el) == Space::Model;
    names.leave(el);
    is_note
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpmn/src/text/tests.rs"]
mod tests;

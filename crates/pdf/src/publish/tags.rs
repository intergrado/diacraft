//! The structure of one page of a published file: a part with the page's name, and in it a figure or a paragraph for each shape that says something.

use std::num::NonZeroU16;

use craft_pdf::write::backend as krilla;
use krilla::tagging::{Identifier, Node, Tag, TagGroup};

/// The part of a page as it is drawn. Its elements stand in one list, each after the one it is in, and point at each other by index.
pub(crate) struct PageTree {
    /// Every element; the first is the page's part.
    elements: Vec<Element>,
}

/// What an element of the tree is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A page, by its name.
    Page(String),
    /// A shape or a group with alt text.
    Figure(String),
    /// The words of a shape. With a text of its own where the letters are drawn as outlines, which hold no characters.
    Paragraph(Option<String>),
    /// A link annotation.
    Link,
}

struct Element {
    kind: Kind,
    children: Vec<Child>,
}

/// What an element holds.
enum Child {
    Element(usize),
    Leaf(Identifier),
}

impl PageTree {
    /// The index of the page's part.
    pub(crate) const PAGE: usize = 0;

    /// The part of the page `name`, with nothing in it yet.
    pub(crate) fn new(name: String) -> PageTree {
        PageTree { elements: vec![Element { kind: Kind::Page(name), children: Vec::new() }] }
    }

    /// Adds an element of `kind` to `parent`, after what that holds already, and gives its index.
    pub(crate) fn add(&mut self, parent: usize, kind: Kind) -> usize {
        let at = self.elements.len();
        self.elements.push(Element { kind, children: Vec::new() });
        self.hold(parent, Child::Element(at));
        at
    }

    /// Puts marked content or an annotation in `element`.
    pub(crate) fn put(&mut self, element: usize, leaf: Identifier) {
        self.hold(element, Child::Leaf(leaf));
    }

    /// Gives `paragraph` its words, for a reader that finds no characters in it.
    pub(crate) fn say(&mut self, paragraph: usize, words: String) {
        if let Some(Element { kind: Kind::Paragraph(said), .. }) = self.elements.get_mut(paragraph) {
            *said = Some(words);
        }
    }

    /// The part as the writer takes it. An element that holds nothing is left out, but for the page itself.
    pub(super) fn into_part(self) -> TagGroup {
        // Each element stands after the one it is in: from the last to the first, what an element holds is made before it.
        let mut made: Vec<Option<TagGroup>> = self.elements.iter().map(|_| None).collect();
        for (at, element) in self.elements.into_iter().enumerate().rev() {
            let mut children = Vec::with_capacity(element.children.len());
            for child in element.children {
                match child {
                    Child::Leaf(leaf) => children.push(Node::Leaf(leaf)),
                    Child::Element(inner) => children.extend(made.get_mut(inner).and_then(Option::take).map(Node::Group)),
                }
            }
            if (at == Self::PAGE || !children.is_empty())
                && let Some(place) = made.get_mut(at)
            {
                *place = Some(group(element.kind, children));
            }
        }
        made.into_iter().next().flatten().unwrap_or_else(|| TagGroup::new(Tag::Part))
    }

    fn hold(&mut self, parent: usize, child: Child) {
        if let Some(parent) = self.elements.get_mut(parent) {
            parent.children.push(child);
        }
    }
}

/// The element of `kind` that holds `children`.
fn group(kind: Kind, children: Vec<Node>) -> TagGroup {
    match kind {
        Kind::Page(name) => {
            let mut part = Tag::Part;
            // The writer has a title on a heading alone. A part takes over the attributes of one, of which only the title is written.
            *part.as_any_mut() = Tag::Hn(NonZeroU16::MIN, Some(name)).as_any().clone();
            TagGroup::with_children(part, children)
        }
        Kind::Figure(alt) => TagGroup::with_children(Tag::Figure(Some(alt)), children),
        Kind::Paragraph(words) => TagGroup::with_children(Tag::P.with_actual_text(words), children),
        Kind::Link => TagGroup::with_children(Tag::Link, children),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/publish/tags/tests.rs"]
mod tests;

//! What the schema of BPMN lets an element say, and which of it is a technical detail: the one table of both.
//!
//! The reader finds the details by this table, the writer puts them in their places by it, and both test them by it ([`test`]). It was made from `BPMN20.xsd` and `Semantic.xsd` of BPMN 2.0.2,
//! whose order of the children it has, and whose types: an element says what each of its layers says, the outermost first.

mod child;
mod fit;
mod form;
mod kind;
mod layers;
mod table;

pub use child::{Child, Holds};
pub use fit::{Unfit, test, test_child};
pub use form::Form;
pub use kind::Kind;

pub(crate) use fit::{is_whole, own_type, test_within};
pub(crate) use form::BLANKS;

use child::Beside;
use layers::{ABSTRACT, BASE, ROLES};
use table::{ELEMENTS, EXTENDED};

/// An element of the model, or a type that some of its children have.
#[derive(Debug)]
pub struct Element {
    /// Its name. A type that no element is called after has the name of the type, in the way of the elements.
    pub name: &'static str,
    layers: &'static [&'static Layer],
    pub content: Content,
    /// The names of what is a detail on this element, though it is said by the drawing on others of the same type.
    besides: &'static [&'static str],
}

/// What one type of the schema adds to the one that it extends.
#[derive(Debug)]
struct Layer {
    attributes: &'static [Attribute],
    children: &'static [Child],
}

/// An attribute that an element may have.
#[derive(Debug)]
pub struct Attribute {
    pub name: &'static str,
    pub form: Form,
    /// What the schema takes it for when it is not there.
    pub usual: Option<&'static str>,
    pub is_required: bool,
    pub is: Is,
}

/// What an attribute or a child of an element is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is {
    /// The drawing says it: a shape, a row, a text or a place holds it.
    Drawn,
    /// The writer makes it again from the rest of the file.
    Made,
    /// What other programs keep on the element stands in it.
    Settings,
    /// A technical detail, wherever the drawing does not say it after all.
    Detail,
    /// It is not kept, and the open or the question before a save names it.
    Left,
}

/// What an element holds beside the children that have a place in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Content {
    Nothing,
    /// Texts, wherever they stand.
    Texts,
    /// Texts, and at most one element of any name.
    Words,
    /// Elements of other namespaces alone.
    Settings,
}

impl Element {
    /// The attributes that it may have.
    pub fn attributes(&self) -> impl Iterator<Item = &'static Attribute> + use<> {
        self.layers.iter().flat_map(|layer| layer.attributes)
    }

    /// The places of its children, in their order.
    pub fn children(&self) -> impl Iterator<Item = &'static Child> + use<> {
        self.layers.iter().flat_map(|layer| layer.children)
    }

    pub fn attribute(&self, name: &str) -> Option<&'static Attribute> {
        self.attributes().find(|attribute| attribute.name == name)
    }

    /// The place of a child called `local`, by its number among all places and with what may stand there.
    pub fn child(&self, local: &str) -> Option<(usize, &'static Child)> {
        self.children().enumerate().find(|(_, child)| child.names.contains(&local))
    }

    /// The attribute `name`, when it is a detail.
    pub fn detail(&self, name: &str) -> Option<&'static Attribute> {
        self.attribute(name).filter(|attribute| self.is_detail(attribute.is, name))
    }

    /// The place of a child called `local`, when that is a detail.
    pub fn detail_child(&self, local: &str) -> Option<(usize, &'static Child)> {
        self.child(local).filter(|(_, child)| self.is_detail(child.is, local))
    }

    fn is_detail(&self, is: Is, name: &str) -> bool {
        is == Is::Detail || is == Is::Drawn && self.besides.contains(&name)
    }

    /// Whether the type of this is `other`'s or extends it. Every element that has an id is of a type that extends the basic one.
    fn extends(&self, other: &Element) -> bool {
        let is_based = || self.layers.first().is_some_and(|first| std::ptr::eq(*first, &BASE));
        let is_listed = || EXTENDED.iter().any(|(base, names)| *base == other.name && names.contains(&self.name));
        std::ptr::eq(self, other) || is_listed() || other.is_abstract() && is_based()
    }

    /// Whether nothing is of this type itself, so that an element has to say of which one it is.
    fn is_abstract(&self) -> bool {
        self.name == ABSTRACT
    }
}

/// The element of the model called `name`.
pub fn element(name: &str) -> Option<&'static Element> {
    let at = ELEMENTS.binary_search_by(|element| element.name.cmp(name)).ok()?;
    ELEMENTS.get(at)
}

/// Whether an element called `local` says who does the work of an activity, a process or a global task (BPMN 10.3.1, 10.3.2).
pub(crate) fn is_role(local: &str) -> bool {
    ROLES.contains(&local)
}

/// Every element of the table, in the order of the names.
pub fn elements() -> &'static [Element] {
    &ELEMENTS
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpmn/src/schema/tests.rs"]
mod tests;

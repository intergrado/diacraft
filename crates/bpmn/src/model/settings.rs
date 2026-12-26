//! What a BPMN file says and no shape shows, in plain values, as one shape, one page or the whole drawing holds it: the settings of other programs, and
//! the technical details of the standard itself.
//!
//! DiaCraft reads no meaning in a setting and changes none, and does nothing with a detail. **Each may hold a password or a token**, so a note, an answer, a log line
//! and an error never name one by a value or a text: a setting goes by its namespace, a count and a size, and a detail by its element and its name.

mod of;
mod same;
mod single;
mod size;
mod spaces;
mod strip;

pub use of::Of;
pub use same::same;
pub use single::{DetailForm, Single, detail_forms, singles, singles_within};
pub use size::{Measure, Past, measure};
pub use spaces::Spaces;
pub use strip::{DETAIL_EXTENSIONS, is_of_another_program, strip_settings};

use diacraft_container::xml::{El, Node};
pub(crate) use same::{Piece, pieces};
pub(crate) use size::measure_element;

use crate::write::model::Text;

/// The settings and the details of one holder: an entry of a drawing, without its key. One with no part and no name is no entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// In the order of [`Of`].
    pub parts: Vec<Part>,
    /// The root elements that the details name, each once, in the order in which they name them. The entry of the whole drawing has those that no entry of a shape or a page leads to besides.
    pub names: Vec<NamedRoot>,
}

/// A root element that a detail names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedRoot {
    /// The id, as the details say it. For an operation it is that of the operation, which stands in the root element.
    pub id: Text,
    pub root: RootRef,
}

/// Where a root element is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RootRef {
    /// At this place in [`Drawing::roots`](super::Drawing::roots), as the reader has it.
    Place(usize),
    /// In the entry with this key, as the drawing has it.
    Key(Text),
}

/// A root element of a file that no diagram shows: a message, a data type, an interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Root {
    pub id: Text,
    /// One part [`Of::Root`], whose details hold the element whole, and the root elements that it names itself.
    pub settings: Settings,
    /// Whether nothing drawn leads to it, so that it is the whole drawing's.
    pub is_of_document: bool,
}

/// What stands on one element of the file and no shape shows. Each part stands alone: it carries every declaration from further out that it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub of: Of,
    /// The declarations that the attributes of other programs need, then those attributes, in the order of the file.
    pub attributes: Vec<(String, String)>,
    /// The elements of other programs and the comments beside them, in the order of the file, each element with the declarations that it needs.
    pub content: Vec<Node>,
    /// The technical details: an element called `details` whose attributes without a prefix are the attributes that are details, and whose children are the children that are, in the order of the
    /// file, with the prefix `bpmn`. Its one attribute with a prefix is `xsi:type`, for a condition that the file does not call formal.
    pub details: Option<El>,
    /// The local name of the element that the details were read from, for a part [`Of::Element`] or [`Of::Behind`] with details.
    pub was: Option<Text>,
    /// What the drawing gave for a name that the file says too, when that is something else.
    pub beside: Option<Text>,
}

impl Part {
    /// A part `of` its holder that says nothing yet.
    pub fn new(of: Of) -> Part {
        Part { of, attributes: Vec::new(), content: Vec::new(), details: None, was: None, beside: None }
    }

    /// Whether it says nothing.
    pub fn is_empty(&self) -> bool {
        self.attributes.is_empty() && self.content.is_empty() && self.details.is_none()
    }

    /// Whether this and `other` say the same of one element, as [`same`] compares two entries. Two holders may each know that element by another word.
    pub(crate) fn says_the_same_as(&self, other: &Part) -> bool {
        std::ptr::eq(self, other) || same::says_the_same(self, other)
    }

    /// The name of the element that is among its details.
    pub(crate) fn name(&self) -> Option<&str> {
        self.details.as_ref()?.attr("name")
    }

    /// Whether this and `other` say the same of one element, whatever name the details of each give it.
    pub(crate) fn says_the_same_unnamed(&self, other: &Part) -> bool {
        same::says_the_same(&self.unnamed(), &other.unnamed())
    }

    /// It without the name among its details, which are none when they say nothing else.
    fn unnamed(&self) -> Part {
        let mut details = self.details.clone();
        if let Some(details) = &mut details {
            details.attrs.retain(|(name, _)| name != "name");
        }
        Part { details: details.filter(|details| !details.attrs.is_empty() || !details.children.is_empty()), ..self.clone() }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/model/settings/tests.rs"]
mod tests;

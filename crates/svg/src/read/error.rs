//! Why a read refused, and what it says beside a drawing it made.
//!
//! **No error holds file content** beyond the name of an SVG element or feature from this module's own list: pasted data is hostile, and a
//! message goes to a person and to a log.

mod feature;
mod note_kind;

pub use feature::Feature;
pub use note_kind::{Note, NoteKind};

use std::fmt;

/// Why [`crate::read::read`] gives nothing. A refused read changes nothing: it returns no shapes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The bytes are not an SVG: not XML, or XML whose root is not `svg`.
    NotSvg,
    /// XML that cannot be read: broken, a document type with declarations, an unknown encoding or too much of it.
    Xml {
        /// The XML reader's class word (`xml_malformed`, `xml_entity_refused`, `xml_too_complex` for too much or too deep).
        class: &'static str,
    },
    /// A document type that declares entities of its own, which are not read and never expanded.
    Entities,
    /// XML written in an older encoding that is read only where every byte of it is plain ASCII, with a byte that is not.
    Encoding {
        /// The encoding's name, one of the XML reader's list.
        name: &'static str,
    },
    /// A value that cannot be read, of an element and attribute named from the reader's own list.
    Malformed {
        /// The element.
        element: &'static str,
        /// What is wrong.
        what: &'static str,
    },
    /// A budget passed.
    TooLarge {
        /// What there was too much of.
        what: &'static str,
        /// The most there may be.
        limit: u64,
    },
    /// Visible content with no editable mapping.
    Unsupported {
        /// Each kind found, once, in a fixed order.
        features: Vec<Feature>,
    },
    /// The SVG draws nothing.
    Empty,
}

impl ReadError {
    /// A stable word for the kind of refusal.
    pub fn class(&self) -> &'static str {
        match self {
            ReadError::NotSvg => "svg_not_svg",
            ReadError::Xml { class } => class,
            ReadError::Entities => "xml_entity_refused",
            ReadError::Encoding { .. } => "xml_malformed",
            ReadError::Malformed { .. } => "svg_malformed",
            ReadError::TooLarge { .. } => "svg_too_large",
            ReadError::Unsupported { .. } => "svg_unsupported",
            ReadError::Empty => "svg_empty",
        }
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::NotSvg => f.write_str("The data is not an SVG drawing."),
            ReadError::Xml { .. } => f.write_str("The SVG drawing cannot be read: its XML is broken or not allowed."),
            ReadError::Entities => {
                f.write_str("The SVG drawing cannot be read: its XML document type declares entities, which DiaCraft does not read.")
            }
            ReadError::Encoding { name } => {
                write!(f, "The SVG drawing is written in {name}, which DiaCraft reads only when every letter in it is plain ASCII. Save it as UTF-8.")
            }
            // i18n: what = a coordinate too large to draw | a negative dash | a negative size | a position that leads too far | a transform that leads too far | a view box that leads too far | an arc too large to draw | an inherited paint here | an odd number of coordinates | an unreadable aspect ratio | an unreadable color | an unreadable coordinate | an unreadable dash pattern | an unreadable fill rule | an unreadable font | an unreadable font size | an unreadable font weight | an unreadable length | an unreadable line cap | an unreadable line join | an unreadable line width | an unreadable list of points | an unreadable offset | an unreadable opacity | an unreadable or negative radius | an unreadable position | an unreadable reference point | an unreadable size | an unreadable text anchor | an unreadable transform | an unreadable view box | an unusable size | path data that cannot be read
            ReadError::Malformed { element, what } => write!(f, "The SVG drawing cannot be read: a {element} element has {what}."),
            // i18n: what = bytes | bytes of font names | bytes of style sheets | characters of text | copies inside one another | declarations in one style rule | elements to draw | gradient stops | levels of nesting | namespaces round one element | path segments | shapes | style rules
            ReadError::TooLarge { what, limit } => write!(f, "The SVG drawing is too large: it holds more than {limit} {what}."),
            ReadError::Unsupported { features } => {
                let mut uses = String::new();
                for (i, feature) in features.iter().enumerate() {
                    if i > 0 {
                        uses.push_str(if i + 1 == features.len() { " and " } else { ", " });
                    }
                    uses.push_str(feature.words());
                }
                write!(f, "The SVG drawing cannot be turned into shapes. It uses {why}.", why = uses)
            }
            ReadError::Empty => f.write_str("The SVG drawing holds nothing to draw."),
        }
    }
}

impl std::error::Error for ReadError {}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/svg/src/read/error/tests.rs"]
mod tests;

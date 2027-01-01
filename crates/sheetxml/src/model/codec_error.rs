//! Why a model could not be encoded or decoded.

use std::fmt;

use diacraft_container::xml::XmlWriteError;

/// Why a model could not be encoded or decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodecError {
    /// A cap of the model, of the XML reader, or of the budget, and the number it passes.
    Limit { what: &'static str, max: u64 },
    /// A part that is not what the vocabulary says: `part` names it (`document`, `page`, ...), and `why` the damage, in words.
    Malformed { part: String, why: &'static str },
    /// A tree the XML writer refused.
    Xml(XmlWriteError),
}

impl CodecError {
    /// The class word: `model_too_complex`, `model_malformed` or `model_xml`.
    pub fn class(&self) -> &'static str {
        match self {
            CodecError::Limit { .. } => "model_too_complex",
            CodecError::Malformed { .. } => "model_malformed",
            CodecError::Xml(_) => "model_xml",
        }
    }

    pub(crate) fn malformed(part: &str, why: &'static str) -> CodecError {
        CodecError::Malformed { part: part.to_owned(), why }
    }
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // i18n: what = Link Data rules of a data set | XML items in one element of a part | XML items in one part | blobs | bytes in one XML attribute | bytes in one part | bytes in one part as written | bytes in the package as written | bytes of an unknown attribute as written | bytes of comment text | bytes of pictures and parts in the drawing | bytes of rule text | bytes of shape data set text | bytes of text in a comment | bytes of text in a rule | bytes of the model in memory | cells in one place | cells of a field of a shape data set | color table entries | columns of a data set | comment authors | comments | conflicts of a data set | connections no data set names | data sets | entries of the shape data sets' change log | fields of a shape data set | issues | items in one part | items in the drawing | levels of a kept element | levels of lists round a paragraph | levels of nested elements in one part | levels of nested shapes | links of a data set | pieces of markup in the records of a data set | masters | namespace prefixes declared by one element | pages | parts | parts in the drawing | parts in the package | rows in a section | rows left out of a data set | rows of a data set | rule sets | rules | sections in a sheet | shape data sets | shapes in a part | shapes linked to a row | sort orders of data sets | styles | values of a row
            CodecError::Limit { what, max } => write!(f, "the drawing holds more than {max} {what}"),
            CodecError::Malformed { part, why } => write!(f, "the {part} part is damaged: {why}"),
            CodecError::Xml(e) => write!(f, "a part cannot be written: {e}"),
        }
    }
}

impl std::error::Error for CodecError {}

impl From<XmlWriteError> for CodecError {
    fn from(e: XmlWriteError) -> CodecError {
        CodecError::Xml(e)
    }
}

impl From<diacraft_doc::DocError> for CodecError {
    fn from(e: diacraft_doc::DocError) -> CodecError {
        match e {
            diacraft_doc::DocError::Limit { what, max } => CodecError::Limit { what, max: u64::try_from(max).unwrap_or(u64::MAX) },
            diacraft_doc::DocError::TooManyPages => {
                CodecError::Limit { what: "pages", max: u64::try_from(diacraft_doc::MAX_PAGES).unwrap_or(u64::MAX) }
            }
            diacraft_doc::DocError::BadName(_) => CodecError::malformed("document", "a name that is empty or too long"),
            _ => CodecError::malformed("document", "a model that breaks the model's own rules"),
        }
    }
}

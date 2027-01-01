//! The text of a document, decoded: what [`XmlText::pull`] and [`XmlText::walk`] read piece by piece.

use std::borrow::Cow;

use crate::limits::XmlLimits;

use super::{El, Encoding, ParseOptions, Parser, Pull, Walk, XmlError, decode};

/// The text of a document, decoded: what [`XmlText::pull`] and [`XmlText::walk`] read piece by piece. UTF-8 is read where it is, and UTF-16 is made into a string of its own, which is held
/// as long as this is ([`ParseSize::copy_bytes`](crate::xml::ParseSize::copy_bytes) says how much).
pub struct XmlText<'b> {
    text: Cow<'b, str>,
    encoding: Encoding,
    mark: usize,
}

/// What an XML document read piece by piece may be: the limits of one tree, which apply to the root's start tag and to each child of the root on its own
/// ([`XmlText::pull`]) or to each step ([`XmlText::walk`]), and the items of the whole document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullLimits {
    /// The limits of a tree. `max_nodes` is the most items **one child of the root** may have, or **one step** of a walk (the start tag of an element that is opened,
    /// with its attributes, is held to it and counts toward the document's); the depth is counted from the root, as a tree's is.
    pub xml: XmlLimits,
    /// The most items the whole document may have: every element, attribute, text run, comment and instruction, in the children and outside them.
    pub max_document_nodes: usize,
}

impl<'b> XmlText<'b> {
    /// Decodes `bytes` (UTF-8 or UTF-16, with or without a byte order mark), refusing what [`parse`](crate::xml::parse) refuses of the bytes' encoding.
    pub fn new(bytes: &'b [u8]) -> Result<XmlText<'b>, XmlError> {
        XmlText::new_with(bytes, ParseOptions::default())
    }

    /// [`XmlText::new`], with `options`: what the document is decoded from is decided here, so give the options that the read of it has too.
    pub fn new_with(bytes: &'b [u8], options: ParseOptions) -> Result<XmlText<'b>, XmlError> {
        let (text, encoding, mark) = decode(bytes, options)?;
        Ok(XmlText { text, encoding, mark })
    }

    /// The document's text as it was decoded (UTF-8 as it is, UTF-16 as the string made of it): what a caller that scans a part for a name reads, once, without making a tree.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Begins to read the document as a stream: gives the root's start tag (its name and attributes, and no children) and a [`Pull`] that gives each child of the root
    /// whole, one at a time, so that what is held is one child's tree and not the document's. **What a tree would refuse, a stream refuses**: the same
    /// documents are well-formed, with the same refusals, at the child they are found in (a part that is damaged late has given its earlier children), and
    /// [`Pull::finish`] reads what follows the root.
    pub fn pull(&self, limits: &PullLimits, options: ParseOptions) -> Result<(Pull<'_>, El), XmlError> {
        Pull::begin(self.walk(limits, options))
    }

    /// Begins a [`Walk`] over the document: its caller says which elements are opened, and is given each child of an open element whole, one at a time, so that a list of
    /// any length that stands at any depth is read holding one entry of it, with everything beside the entries and with the place of each in the bytes.
    pub fn walk(&self, limits: &PullLimits, options: ParseOptions) -> Walk<'_> {
        let mut parser = Parser::new(&self.text, self.encoding, self.mark, &limits.xml, options);
        parser.max_total = limits.max_document_nodes;
        Walk::new(parser)
    }
}

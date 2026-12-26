//! Where the links of a text stand once its characters are others than those the file had.

use crate::held::stamp::Stamp;

/// Where the links of a text stand (`OdfText.links`): **the answer of the edit that moved them**, beside the file's paragraphs, which stay as they were read.
///
/// The list says all of the links of the text: one of the file's that has no place in it stands nowhere. It counts while the text has the characters it was made for, whoever changed them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OdfLinks {
    /// The stamp of the characters of the whole text ([`crate::stamp_characters`]).
    pub characters: Stamp,
    /// How many links have no place because the text round them was replaced and their words are nowhere in it. A link whose words a person took out is not counted.
    pub lost: u32,
    /// The places, in the order they have in the text. A link that a line break divided has one for each of its parts.
    pub places: Vec<OdfLinkPlace>,
}

/// One place of a link: the link by its run among the file's paragraphs, and the characters of the text it stands round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OdfLinkPlace {
    /// The number of the file's paragraph (`OdfText.paragraphs`).
    pub paragraph: u32,
    /// The number of its run whose element is the link.
    pub run: u32,
    /// The number of the paragraph of the text, counted by its line breaks.
    pub at: u32,
    /// The first character of that paragraph.
    pub from: u32,
    /// The character before which the link ends.
    pub to: u32,
}

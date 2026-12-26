//! What kind of text a block of text is.

use crate::anchor::Anchor;
use crate::error::Error;
use crate::limits::{MAX_HEADING_LEVEL, MAX_LIST_LEVEL};

/// The kind of a block of text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextKind {
    /// A paragraph.
    Paragraph,
    /// A heading of level 1 to 9. A listed one has a number and stands in the contents; an unlisted one, such as a heading of a description, has neither.
    Heading {
        /// The level, 1 to 9.
        level: u8,
        /// The name a link may go to; a listed heading without one is given one.
        anchor: Option<Anchor>,
        /// Whether the heading is numbered and stands in the contents.
        listed: bool,
    },
    /// A quotation.
    Quote,
    /// Code, whose lines are parted by a line feed.
    Code,
    /// An item of a list at level 0 to 8, with a number when the list is numbered.
    ListItem {
        /// The level, 0 to 8.
        level: u8,
        /// The number of the item in a numbered list; none for a bullet.
        number: Option<u32>,
    },
    /// A further paragraph of the list item above.
    ListMore {
        /// The level of the item, 0 to 8.
        level: u8,
    },
}

impl TextKind {
    /// Refuses a level outside its range.
    pub(crate) fn check(&self) -> Result<(), Error> {
        match self {
            Self::Heading { level, .. } if !(1..=MAX_HEADING_LEVEL).contains(level) => Err(Error::HeadingLevel),
            Self::ListItem { level, .. } | Self::ListMore { level } if *level > MAX_LIST_LEVEL => Err(Error::ListLevel),
            _ => Ok(()),
        }
    }
}

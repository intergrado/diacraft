//! A stretch of text of one style, with or without a link.

use crate::link::Link;

/// A stretch of text of one style. A line feed in the text is a line break.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    /// The text; a line feed breaks the line.
    pub text: String,
    /// How the text is set.
    pub style: Style,
    /// Where the text goes when it is followed; none for plain text.
    pub link: Option<Link>,
}

/// How a run is set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    /// Bold text.
    pub bold: bool,
    /// Italic text.
    pub italic: bool,
    /// Struck-through text.
    pub strike: bool,
    /// Text set as code.
    pub code: bool,
}

impl Run {
    /// A run of `text` with no style and no link.
    pub fn plain(text: impl Into<String>) -> Run {
        Run { text: text.into(), ..Run::default() }
    }

    /// The bytes the run holds, counted against a report's text.
    pub(crate) fn bytes(&self) -> usize {
        self.text.len().saturating_add(self.link.as_ref().map_or(0, Link::bytes))
    }
}

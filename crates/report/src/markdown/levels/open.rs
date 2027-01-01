//! A quote or list item that is open while the lines of a text are counted.

use super::{CODE_INDENT, indent, interrupts, is_blank, marker, quoted};

/// An open quote or list item.
#[derive(Clone, Copy)]
pub(super) struct Open {
    /// The blanks before each further line of a list item; none for a quote.
    pub(super) indent: Option<usize>,
    /// Whether its last line holds text, so that a line without its mark may go on with the paragraph.
    pub(super) goes_on: bool,
}

impl Open {
    /// What of `line` stands inside; none when the line ends the quote or the item.
    pub(super) fn inside<'a>(&self, line: &'a str) -> Option<&'a str> {
        let text = line.trim_start_matches([' ', '\t']);
        match self.indent {
            None if indent(line) < CODE_INDENT && text.starts_with('>') => Some(quoted(text)),
            None => (self.goes_on && !is_blank(line) && !interrupts(line)).then_some(line),
            Some(_) if is_blank(line) => Some(""),
            Some(indent_of_item) if indent(line) >= indent_of_item => line.get(indent_of_item..),
            Some(_) => (self.goes_on && !interrupts(line) && marker(text).is_none()).then_some(text),
        }
    }
}

//! One piece of a help page, and the makers that write a table of them.

/// One piece of the help page.
#[derive(Clone, Copy, Debug)]
pub enum Entry {
    /// An empty line.
    Blank,
    /// A line that names a section (`Commands:`).
    Heading { key: &'static str, text: &'static str },
    /// A heading and the words that follow it on its line and the lines after: `Usage:`, `Fonts:` and `Exit status:`. A usage's words are painted as a usage line.
    Lead { key: &'static str, label: &'static str, text: &'static str, usage: bool },
    /// A usage line of a command, at indent 2. Never translated.
    Synopsis { text: &'static str },
    /// A paragraph at an indent. With `goes_on`, it and the paragraph after it are one paragraph, joined as the [`Joint`] says.
    Para { key: &'static str, indent: u8, text: &'static str, goes_on: Option<Joint> },
    /// An option or a variable and what it does: the label at the indent, the description from the column `col` (on the next line when the label is too long to leave room). `names`:
    /// the label is a name to type or set and not an option with its places to fill in.
    Row { key: &'static str, indent: u8, label: &'static str, col: u8, text: &'static str, names: bool },
}

/// What stands between a paragraph and the one it goes on into, in English. Two wide characters that would meet stand with nothing between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joint {
    /// A blank: the next one goes on in the line.
    Space,
    /// A line break: the next one begins a line.
    Line,
}

/// An empty line.
pub const fn blank() -> Entry {
    Entry::Blank
}

/// A section's heading.
pub const fn heading(key: &'static str, text: &'static str) -> Entry {
    Entry::Heading { key, text }
}

/// A heading followed by its words (`Fonts:` and `Exit status:`).
pub const fn lead(key: &'static str, label: &'static str, text: &'static str) -> Entry {
    Entry::Lead { key, label, text, usage: false }
}

/// `Usage:` and the usage line after it.
pub const fn usage(key: &'static str, label: &'static str, text: &'static str) -> Entry {
    Entry::Lead { key, label, text, usage: true }
}

/// A command's usage line.
pub const fn synopsis(text: &'static str) -> Entry {
    Entry::Synopsis { text }
}

/// A paragraph.
pub const fn para(key: &'static str, indent: u8, text: &'static str) -> Entry {
    Entry::Para { key, indent, text, goes_on: None }
}

/// A paragraph that goes on into the next one: a long paragraph is written in pieces, each with a row of its own in a catalog.
pub const fn para_goes_on(key: &'static str, indent: u8, joint: Joint, text: &'static str) -> Entry {
    Entry::Para { key, indent, text, goes_on: Some(joint) }
}

/// An option and its description.
pub const fn row(key: &'static str, indent: u8, label: &'static str, col: u8, text: &'static str) -> Entry {
    Entry::Row { key, indent, label, col, text, names: false }
}

/// An environment variable and its description.
pub const fn variable(key: &'static str, indent: u8, label: &'static str, col: u8, text: &'static str) -> Entry {
    Entry::Row { key, indent, label, col, text, names: true }
}

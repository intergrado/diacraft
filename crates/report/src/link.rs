//! A link that is safe to write: the one gate every address passes.

use crate::anchor::Anchor;
use crate::limits::MAX_ADDRESS_BYTES;

/// The starts of the addresses a link takes.
const SCHEMES: [&str; 5] = ["http://", "https://", "ftp://", "ftps://", "mailto:"];

/// Where a run of text goes when it is clicked. Its contents are private: [`Link::address`] is the one way in for an address, so no writer can meet an unsafe one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    to: To,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum To {
    Address(String),
    Anchor(Anchor),
}

/// Where a link goes, for a writer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target<'a> {
    /// A web, FTP or mail address, as [`Link::address`] took it.
    Address(&'a str),
    /// A place in the same document.
    Anchor(&'a Anchor),
}

impl Link {
    /// A link to an address, or `None` for a text that is not one a web page may follow. Blanks and control characters at both ends are taken off. What is left starts with `http://`,
    /// `https://`, `ftp://`, `ftps://` or `mailto:` in any letter case, has something after it, is at most [`MAX_ADDRESS_BYTES`] bytes, and holds no blank, control character, double
    /// quote, angle bracket, backslash or backtick, nor `U+FFFE` or `U+FFFF`, which a page cannot hold.
    pub fn address(text: &str) -> Option<Link> {
        let text = text.trim_matches(|c: char| c.is_whitespace() || c.is_control());
        if text.len() > MAX_ADDRESS_BYTES || text.chars().any(is_unsafe) {
            return None;
        }
        let followed = SCHEMES
            .iter()
            .any(|scheme| text.len() > scheme.len() && text.get(..scheme.len()).is_some_and(|start| start.eq_ignore_ascii_case(scheme)));
        followed.then(|| Link { to: To::Address(text.to_owned()) })
    }

    /// A link to a place in the same document.
    pub fn anchor(anchor: Anchor) -> Link {
        Link { to: To::Anchor(anchor) }
    }

    /// Where the link goes.
    pub fn target(&self) -> Target<'_> {
        match &self.to {
            To::Address(address) => Target::Address(address),
            To::Anchor(anchor) => Target::Anchor(anchor),
        }
    }

    /// The bytes the link holds, counted against a report's text.
    pub(crate) fn bytes(&self) -> usize {
        match &self.to {
            To::Address(address) => address.len(),
            To::Anchor(anchor) => anchor.as_str().len(),
        }
    }
}

/// Whether `c` stands nowhere inside an address.
fn is_unsafe(c: char) -> bool {
    c.is_whitespace() || c.is_control() || matches!(c, '"' | '<' | '>' | '\\' | '`' | '\u{fffe}' | '\u{ffff}')
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/report/src/link/tests.rs"]
mod tests;

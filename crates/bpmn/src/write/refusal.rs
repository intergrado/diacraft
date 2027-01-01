//! Why no file is written, in words.

use std::fmt;

/// Why no file is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A fault of the program: what is wrong with the file it was about to write.
    Fault(String),
    /// A limit that the file would pass, in a sentence that names it.
    Limit(String),
}

impl Refusal {
    /// A limit, and that exporting fewer pages is the way out of it when the drawing has several.
    pub(super) fn with_the_way_out(self, has_several_pages: bool) -> Refusal {
        match self {
            Refusal::Limit(words) if has_several_pages => Refusal::Limit(format!("{words}. Export with fewer pages")),
            refusal => refusal,
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::Fault(what) => write!(out, "this drawing could not be saved as a process model: {what}"),
            Refusal::Limit(words) => out.write_str(words),
        }
    }
}

impl std::error::Error for Refusal {}

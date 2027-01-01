//! A mistake of a script, with its place.

mod code;
mod keeper;

pub use code::ProblemCode;
pub(crate) use keeper::Keeper;

/// A mistake of a script. The reader gives the code and the values; the sentence is the caller's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The line of the element at fault, from 1. Of a list, a quote or a comment that is never closed, the place where its statement or it opened.
    pub line: usize,
    /// The character of that line, from 1.
    pub column: usize,
    pub code: ProblemCode,
    /// The name of the table it is about, when there is one.
    pub table: Option<String>,
    /// The name at fault, or what stands there: at most 40 characters of the script, with those left out that could make them read as other text.
    pub found: String,
}

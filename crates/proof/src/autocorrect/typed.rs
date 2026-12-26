//! What AutoCorrect is asked about: the text round the caret when a character has just been typed.

use super::Quotes;

/// The most characters before the caret that the rules read.
pub const MAX_BEFORE_CHARS: usize = 256;

/// The text round the caret when a character has just been typed.
#[derive(Clone, Copy, Debug)]
pub struct Typed<'a> {
    /// The paragraph up to the caret, with the character just typed at its end: a line end for Enter. Its last [`MAX_BEFORE_CHARS`] characters are enough, and no more
    /// are read.
    pub before: &'a str,
    /// What follows the caret in the paragraph.
    pub after: &'a str,
    /// Whether `before` begins where the paragraph does. A word cut at the start of a longer paragraph's end is left alone.
    pub paragraph_start: bool,
    /// The tag of the language the character is typed in (`en-US`). Empty, `x-none` and the like mean no language, and a text that is no tag is read as none.
    pub language: &'a str,
    /// The quotation marks of that language.
    pub quotes: Quotes,
}

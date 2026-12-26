//! What a read of the file just made gives the writer.

use super::WordsOutput;
use crate::read::MemberOutput;

/// What the writer can tell only from a read of the file it made: where the markup puts the members of its groups, and the formatting that it gives the words.
#[derive(Default)]
pub(crate) struct Outputs {
    pub places: Vec<MemberOutput>,
    pub words: Vec<WordsOutput>,
}

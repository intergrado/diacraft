//! What a person should know of a run beside its numbers.

use crate::check::Place;

/// A note: what it is about, what it is, and one or two sentences.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub at: Place,
    pub kind: NoteKind,
    pub words: String,
}

/// What a note is, apart from its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoteKind {
    /// More tokens reached an end event than arrived.
    MoreEnds,
    /// Tokens wait at a join for a branch that never comes.
    WaitAtJoin,
    /// Tokens wait for a message or a signal that never comes.
    WaitForMessage,
    /// Tokens wait for resources that never come free.
    WaitForResources,
    /// Tokens were still in the process when the run ended.
    Inside,
    /// The run came to a limit.
    Limit,
    /// The run ended before its warm-up was over, so it has no figures.
    BeforeWarmUp,
}

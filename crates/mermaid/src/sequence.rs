//! A Mermaid sequence diagram as plain values: its participants, its boxes and, in one flat list in the order of the text, its steps.
//!
//! The steps nest by [`Step::Open`], [`Step::Highlight`] and [`Step::Close`], so nothing that reads them has to recurse.

mod arrow;
mod claim;
mod keyword;
mod numbers;
mod parse;
mod statement;

pub(crate) use claim::names_participant;
pub(crate) use parse::Parser;

use crate::notes::Notes;

/// A sequence diagram.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sequence {
    /// In the order the text first names them, which is the order of the columns.
    pub participants: Vec<Participant>,
    /// The boxes, in the order the text opens them.
    pub groups: Vec<Group>,
    /// In the order of the text.
    pub steps: Vec<Step>,
    /// The title over the diagram: the `title` statement's, or else the front matter's.
    pub heading: Option<String>,
    /// The accessible title and description, `None` where the text gives none.
    pub title: Option<String>,
    pub description: Option<String>,
    pub notes: Notes,
}

/// A column of the diagram, whatever keyword made it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Participant {
    pub id: String,
    /// The lines of its label, with an LF between two. The id where the text gives none.
    pub label: String,
    pub is_actor: bool,
    /// The place of its box in [`Sequence::groups`].
    pub group: Option<usize>,
    /// The place in [`Sequence::steps`] of the message that makes it.
    pub created_by: Option<usize>,
    /// The place in [`Sequence::steps`] of the message that ends it.
    pub destroyed_by: Option<usize>,
}

/// A `box` round participants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub label: String,
    /// A CSS colour as it is written, `None` for no colour.
    pub colour: Option<String>,
}

/// One statement's part in the diagram.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Message(Message),
    Note(Note),
    /// A bar starts on the lifeline of the participant at this place.
    Activate(usize),
    /// The bar opened last on that lifeline ends.
    Deactivate(usize),
    /// A block opens. `is_divided` says whether it has a section.
    Open {
        block: Block,
        label: String,
        is_divided: bool,
    },
    /// The next part of the innermost open block, with its text.
    Section(String),
    /// The innermost open block or highlight closes.
    Close,
    /// A `rect` opens, with its colour as it is written.
    Highlight(Option<String>),
}

/// The word that opens a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Loop,
    Optional,
    Break,
    Alternative,
    /// `par` and `par_over`.
    Parallel,
    Critical,
}

/// A message from one participant to another, or to itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// The places of its participants in [`Sequence::participants`].
    pub from: usize,
    pub to: usize,
    pub line: Line,
    pub begin: Head,
    pub end: Head,
    /// Its text, with its number before it where numbers are shown.
    pub label: String,
    /// A `+`: a bar starts on the receiver.
    pub activates: bool,
    /// A `-`: the sender's bar ends.
    pub deactivates: bool,
}

/// A note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub place: NotePlace,
    pub label: String,
}

/// Where a note stands, by the places of its participants in [`Sequence::participants`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotePlace {
    LeftOf(usize),
    RightOf(usize),
    /// Over one participant or over two.
    Over(usize, Option<usize>),
}

/// The line of a message, which names the master it is drawn with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// A solid line with the master `message`.
    Call,
    /// A dotted line with the master `reply-message`.
    Reply,
    /// A solid line with the master `async-message`.
    Signal,
}

/// What stands at an end of the line of a message: the line end the drawing shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    None,
    /// The head of a call.
    Filled,
    /// The head of a reply and of a signal.
    Open,
    Cross,
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/sequence/tests.rs"]
mod tests;

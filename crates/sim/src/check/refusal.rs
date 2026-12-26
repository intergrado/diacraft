//! Why a model is not looked at.

use std::fmt;

use crate::limits::MAX_NAME_CHARS;
use crate::words::count;

/// A model over a limit, or one with a broken reference. A program made it so, and no person can mend it in the drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub kind: RefusalKind,
    /// The count and the limit, or what is broken.
    pub words: String,
}

/// What a model is refused for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RefusalKind {
    /// Too many elements.
    Elements,
    /// Too many sequence flows.
    Flows,
    /// Too many message flows.
    MessageFlows,
    /// Too many processes.
    Processes,
    /// Too many sub-processes in each other.
    Nesting,
    /// Too many resources.
    Resources,
    /// Too many needs of all activities together.
    Needs,
    /// A name that is too long.
    Name,
    /// A position outside its list.
    Missing,
    /// An element stands in what is no sub-process of its process.
    Parent,
    /// Sub-processes stand in each other in a circle.
    Circle,
    /// A sequence flow leaves its process or sub-process.
    Crossing,
    /// An event stands on the edge of what is no activity beside it.
    Boundary,
    /// A list of the scenario is not as long as the model's.
    Lists,
}

impl Refusal {
    /// Refuses `found` things of a kind when there are more than `most`.
    pub(crate) fn over(kind: RefusalKind, found: usize, what: &str, most: usize) -> Result<(), Self> {
        if found <= most {
            return Ok(());
        }
        let words = format!("This process has {} {what}. A simulation takes up to {}.", count(found), count(most));
        Err(Self { kind, words })
    }

    /// Refuses a name of more than [`MAX_NAME_CHARS`] characters.
    pub(crate) fn long_name(name: &str) -> Result<(), Self> {
        // A name has at least as many bytes as characters, so most names are not counted.
        if name.len() <= MAX_NAME_CHARS {
            return Ok(());
        }
        let length = name.chars().count();
        if length <= MAX_NAME_CHARS {
            return Ok(());
        }
        let words = format!("This process has a name of {} characters. A simulation takes up to {}.", count(length), count(MAX_NAME_CHARS));
        Err(Self { kind: RefusalKind::Name, words })
    }

    /// Refuses what `what` says is broken.
    pub(crate) fn broken(kind: RefusalKind, what: &str) -> Self {
        Self { kind, words: format!("This process cannot be simulated: {what}.") }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.words)
    }
}

impl std::error::Error for Refusal {}

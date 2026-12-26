//! One thing a check has to say.

use super::{FindingKind, Place};

/// A finding: how much it matters, what it is about, what it is, and one or two sentences for a person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub weight: Weight,
    pub at: Place,
    pub kind: FindingKind,
    pub words: String,
}

/// How much a finding matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weight {
    /// There is no run.
    Stops,
    /// A value is missing. The run takes its default, and the window marks the element.
    Missing,
    /// The run is as it is drawn, and may not be what the person meant.
    Warns,
}

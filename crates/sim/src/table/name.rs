//! Which tables there are.

/// A table of the results.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TableName {
    Processes,
    Elements,
    Resources,
    /// How the run went, and its notes.
    Run,
}

impl TableName {
    /// The name in words.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::Processes => "Processes",
            Self::Elements => "Elements",
            Self::Resources => "Resources",
            Self::Run => "Run",
        }
    }
}

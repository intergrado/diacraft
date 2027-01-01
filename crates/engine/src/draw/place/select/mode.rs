//! Which of the Select by Type dialog's three lists a selection asks: one mode at a time.

/// The list a selection by mode reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Type,
    Role,
    Layer,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Type, Mode::Role, Mode::Layer];

    /// The word the commands take.
    pub const fn word(self) -> &'static str {
        match self {
            Mode::Type => "type",
            Mode::Role => "role",
            Mode::Layer => "layer",
        }
    }

    /// The mode a word names, whatever its case.
    pub fn from_word(word: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.word().eq_ignore_ascii_case(word.trim()))
    }
}

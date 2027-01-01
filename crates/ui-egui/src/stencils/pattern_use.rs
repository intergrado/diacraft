//! What a pattern master patterns: a fill, a line or the end of a line.

pub(crate) mod offers;

mod picture;
mod row;

use serde_json::Value;

/// What a pattern master patterns: a fill, a line or the end of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternUse {
    Fill,
    Line,
    End,
}

impl PatternUse {
    pub(crate) const ALL: [PatternUse; 3] = [PatternUse::Fill, PatternUse::Line, PatternUse::End];

    /// The word of `stencil.list`'s `pattern` and of the `kind` of the pattern commands.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            PatternUse::Fill => "fill",
            PatternUse::Line => "line",
            PatternUse::End => "line_end",
        }
    }

    /// The kind that `word` names, in any case.
    pub(crate) fn from_word(word: &str) -> Option<PatternUse> {
        PatternUse::ALL.into_iter().find(|kind| kind.word().eq_ignore_ascii_case(word.trim()))
    }

    /// The word of `stencil.list`'s `pattern`.
    pub(in crate::stencils) fn read(v: &Value) -> Option<PatternUse> {
        PatternUse::ALL.into_iter().find(|kind| v.as_str() == Some(kind.word()))
    }
}

//! What a drawing says of a thing in one respect.

use std::fmt;

use super::settings::Entry;

/// The most that two places may differ in units of the diagram, with a little for the arithmetic.
const NEAR: f64 = 0.001 + 1.0e-6;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Said {
    Words(String),
    /// An id that the drawing does not keep: the one that a file gives to the thing, if the file has it.
    Made(String),
    /// Places and sizes in units of the diagram.
    Numbers(Vec<f64>),
    /// What the thing keeps of the settings of other programs.
    Settings(Entry),
}

impl Said {
    /// Whether the drawing of a file may say `other` where the one that was saved says `one`.
    pub(super) fn are_same(one: Option<&Said>, other: Option<&Said>) -> bool {
        match (one, other) {
            (Some(Said::Words(one) | Said::Made(one)), Some(Said::Words(other))) => one == other,
            // Neither keeps an id, for the file has no such thing.
            (Some(Said::Made(_)) | None, Some(Said::Made(_)) | None) => true,
            (Some(Said::Numbers(one)), Some(Said::Numbers(other))) => {
                one.len() == other.len() && one.iter().zip(other).all(|(one, other)| (one - other).abs() <= NEAR)
            }
            (Some(Said::Settings(one)), Some(Said::Settings(other))) => one.says_the_same_as(other),
            _ => false,
        }
    }

    /// The words, empty for numbers and settings.
    pub(super) fn words(&self) -> &str {
        match self {
            Said::Words(words) | Said::Made(words) => words,
            Said::Numbers(_) | Said::Settings(_) => "",
        }
    }
}

impl fmt::Display for Said {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Said::Words(words) => write!(f, "{words:?}"),
            Said::Made(id) => write!(f, "{id:?} (made)"),
            Said::Numbers(numbers) => write!(f, "{numbers:?}"),
            Said::Settings(entry) => write!(f, "{entry}"),
        }
    }
}

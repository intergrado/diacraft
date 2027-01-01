//! What is done to the points.

/// What is done to the points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Double,
    Halve,
}

impl Act {
    pub(crate) fn from_word(word: &str) -> Option<Act> {
        match word {
            "double" => Some(Act::Double),
            "halve" => Some(Act::Halve),
            _ => None,
        }
    }

    pub(crate) const fn word(self) -> &'static str {
        match self {
            Act::Double => "double",
            Act::Halve => "halve",
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/connectors/conn_edges/act/tests.rs"]
mod tests;

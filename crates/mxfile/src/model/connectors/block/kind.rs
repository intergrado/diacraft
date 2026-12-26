//! What draw.io draws of a connector that is no line: a wide arrow, a pair of lines, or an arrow that goes straight from end to end.

/// What draw.io draws of a connector that is no line: a wide arrow, a pair of lines, or an arrow that goes straight from end to end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `flexArrow` and `arrowConnector`: a closed outline along the route, with a head at each end that has an arrow.
    Arrow,
    /// `link`: two lines along the route, open at both ends.
    Link,
    /// `arrow`: a closed outline straight from the begin to the end, whatever bends the route has, that does not grow with its line.
    Straight,
}

impl Kind {
    /// The word its row holds.
    pub(super) fn word(self) -> &'static str {
        match self {
            Kind::Arrow => "arrow",
            Kind::Link => "link",
            Kind::Straight => "straight",
        }
    }

    /// The kind a row's word names.
    pub(super) fn of_word(word: &str) -> Option<Kind> {
        [Kind::Arrow, Kind::Link, Kind::Straight].into_iter().find(|kind| kind.word() == word)
    }

    /// Whether the outline is closed, so that it takes a fill.
    pub fn is_closed(self) -> bool {
        self != Kind::Link
    }
}

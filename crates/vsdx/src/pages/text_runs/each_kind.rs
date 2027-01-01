//! One thing for each kind of runs.

use super::kind::Kind;

/// One `T` for each [`Kind`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct EachKind<T> {
    letters: T,
    paragraphs: T,
    tabs: T,
}

/// The rows that the runs of each kind stood on, one for each run in the order of the text. `None` for a kind whose runs have the numbers they had.
pub(super) type RunRows = EachKind<Option<Vec<u32>>>;

impl<T> EachKind<T> {
    /// What `make` gives for each kind.
    pub(super) fn of(mut make: impl FnMut(Kind) -> T) -> EachKind<T> {
        EachKind { letters: make(Kind::Letters), paragraphs: make(Kind::Paragraphs), tabs: make(Kind::Tabs) }
    }

    pub(super) fn get(&self, kind: Kind) -> &T {
        match kind {
            Kind::Letters => &self.letters,
            Kind::Paragraphs => &self.paragraphs,
            Kind::Tabs => &self.tabs,
        }
    }

    pub(super) fn get_mut(&mut self, kind: Kind) -> &mut T {
        match kind {
            Kind::Letters => &mut self.letters,
            Kind::Paragraphs => &mut self.paragraphs,
            Kind::Tabs => &mut self.tabs,
        }
    }

    /// Whether `is_so` says yes for one of them.
    pub(super) fn any(&self, mut is_so: impl FnMut(&T) -> bool) -> bool {
        Kind::ALL.into_iter().any(|kind| is_so(self.get(kind)))
    }
}

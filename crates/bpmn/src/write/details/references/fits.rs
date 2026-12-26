//! How many elements fit a reference, and which of them it leads to.

/// How many elements fit, with the last that was met: those that kept their id, and those that got a new one.
#[derive(Clone, Copy, Default)]
pub(super) struct Fits {
    pub(super) kept: Option<(usize, usize)>,
    pub(super) new: Option<(usize, usize)>,
}

impl Fits {
    pub(super) fn add(&mut self, more: Fits) {
        let sum = |one: Option<(usize, usize)>, other: Option<(usize, usize)>| match (one, other) {
            (Some((count, _)), Some((more, last))) => Some((count.saturating_add(more), last)),
            (one, other) => other.or(one),
        };
        (self.kept, self.new) = (sum(self.kept, more.kept), sum(self.new, more.new));
    }

    /// The one that a reference of a holder leads to, which got a new id when `is_new` holds: the only one, else the only one that fared as the holder did.
    pub(super) fn choose(self, is_new: bool) -> Option<usize> {
        let alike = if is_new { self.new } else { self.kept };
        match (self.kept, self.new) {
            (Some((1, at)), None) | (None, Some((1, at))) => Some(at),
            _ => alike.filter(|(count, _)| *count == 1).map(|(_, at)| at),
        }
    }
}

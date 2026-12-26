//! Which letter of the box's text a letter is, whatever stands round it now.

/// Which letter it is, whatever stands round it now: a letter of the text the box opened on, by its place there, or a letter typed since, by its number among all of them. No two letters
/// of a box are one, and the ones that stay keep their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Letter {
    Kept(usize),
    New(usize),
}

impl Letter {
    /// The letter `count` after it, of those that came as it did.
    pub(super) fn after(self, count: usize) -> Letter {
        match self {
            Letter::Kept(at) => Letter::Kept(at.saturating_add(count)),
            Letter::New(at) => Letter::New(at.saturating_add(count)),
        }
    }

    /// How many letters `other` is after it; `None` for one that is before it or came the other way.
    pub(super) fn until(self, other: Letter) -> Option<usize> {
        match (self, other) {
            (Letter::Kept(from), Letter::Kept(to)) | (Letter::New(from), Letter::New(to)) => to.checked_sub(from),
            _ => None,
        }
    }
}

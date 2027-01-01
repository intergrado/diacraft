//! What curves take of the room of a scene: the points they add, the work of their splines and the text of their constructors.

/// An amount of each: what is left of a scene's room, or what a read took of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::edit::scene) struct Budget {
    pub(super) points: usize,
    pub(super) work: u64,
    pub(super) text: usize,
}

impl Budget {
    /// Whether there is as much of each here as `more` has.
    pub(super) fn holds(self, more: Budget) -> bool {
        self.points >= more.points && self.work >= more.work && self.text >= more.text
    }

    /// What was taken between `self`, what was left before, and `end`, what is left now.
    pub(in crate::edit::scene) fn less(self, end: Budget) -> Budget {
        Budget { points: self.points.saturating_sub(end.points), work: self.work.saturating_sub(end.work), text: self.text.saturating_sub(end.text) }
    }

    /// Each with what `more` has of it.
    pub(super) fn plus(self, more: Budget) -> Budget {
        Budget {
            points: self.points.saturating_add(more.points),
            work: self.work.saturating_add(more.work),
            text: self.text.saturating_add(more.text),
        }
    }
}

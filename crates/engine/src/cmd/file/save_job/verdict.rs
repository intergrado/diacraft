//! What a session is told of a save that was made beside it.

/// What a session is told of a save that was made beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    /// The drawing is the one that was saved: it is clean.
    Saved,
    /// The drawing was changed after the save was taken from it: it stands on the file and is unsaved.
    Behind,
    /// The drawing was closed or replaced: the session is told nothing.
    Gone,
}

impl Verdict {
    /// The verdict for a save that was taken from the version `then` of a drawing, which is `there` in the session or not and has the version `now`. **A drawing of another version is never clean.**
    pub(super) const fn of(then: usize, now: usize, there: bool) -> Verdict {
        match (there, then == now) {
            (false, _) => Verdict::Gone,
            (true, true) => Verdict::Saved,
            (true, false) => Verdict::Behind,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/file/save_job/verdict/tests.rs"]
mod tests;

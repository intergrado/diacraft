//! What the person has answered about one drawing.

/// What the person has answered about one drawing while something waits for the answers, and what of it did not reach a file. It goes with the drawing when another comes to the front, so
/// that a Don't Save to one says nothing about another.
#[derive(Debug, Default)]
pub(crate) struct Answers {
    /// The person said Don't Save to the drawing.
    pub(super) drawing_discarded: bool,
    /// The master windows and the stencils the person said Don't Save to, by their ids.
    pub(super) discarded: Vec<String>,
    /// The stencils that were written, and whose files the browser did not hand over.
    pub(super) undelivered: Vec<String>,
}

impl Answers {
    /// Forgets every Don't Save: something is asked for anew, or was called off. What did not reach a file stays.
    pub(super) fn forget(&mut self) {
        self.drawing_discarded = false;
        self.discarded.clear();
    }

    /// Whether the person said Don't Save to the master window or the stencil `id`.
    pub(super) fn discards(&self, id: &str) -> bool {
        self.discarded.iter().any(|d| d == id)
    }
}

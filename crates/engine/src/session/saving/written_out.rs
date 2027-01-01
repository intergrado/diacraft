//! **A command that writes the drawing out reads it from a copy with every picture drawn**. The copy differs from the drawing by a cache and by nothing else.

use std::sync::Arc;

use diacraft_doc::Document;

use super::Session;

impl Session {
    /// Runs `f` while the open document is `copy`, and then puts the drawing back as it was. `copy` is the drawing with PNGs added to its cache, or `None` when it needs none. `f` must not edit the
    /// drawing: what it puts in is undone.
    pub(crate) fn written_from<T>(&mut self, copy: Option<Document>, f: impl FnOnce(&mut Session) -> T) -> T {
        let Some(copy) = copy else { return f(self) };
        let Some(state) = self.state.as_mut() else { return f(self) };
        let held = std::mem::replace(&mut state.doc, Arc::new(copy));
        let out = f(self);
        if let Some(state) = self.state.as_mut() {
            state.doc = held;
        }
        out
    }
}

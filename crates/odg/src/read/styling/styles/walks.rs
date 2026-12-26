//! What a walk over a style and the styles above it found, kept on the style so that each is walked once.

use std::cell::OnceCell;

use crate::read::styling::words::{Down, WordsSaid};

/// What walks up from one style found.
#[derive(Default)]
pub(crate) struct Walks {
    /// The words of the style and its parents together, and the last style of the walk up them, once a shape asked for it.
    pub(super) words_up: OnceCell<(WordsSaid, Option<usize>)>,
    /// The alignments of a shape of this automatic style whose words run down, once one asked for them.
    pub(super) down: OnceCell<Down>,
}

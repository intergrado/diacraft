//! What becomes of an entry when the drawing changes.

/// What [`Simulation::rewrite`](crate::Simulation::rewrite) does with an entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    /// It stays as it is.
    Keep,
    /// It goes.
    Drop,
    /// It names the first of these from now on, and a copy after the last entry names each of the others. With none it goes.
    To(Vec<String>),
    /// It stays, and a copy after the last entry names each of these.
    Also(Vec<String>),
}

//! What the caller chooses of a read.

use crate::{Dialect, Encoding};

/// What the caller chooses of a read. The default tells the dialect and the encoding from the script itself.
#[derive(Clone, Copy, Default)]
pub struct ReadOptions<'a> {
    /// `None` tells it from the marks each dialect leaves in a script.
    pub dialect: Option<Dialect>,
    /// `None` tells it from the bytes.
    pub encoding: Option<Encoding>,
    /// Asked before each statement: the read ends once it answers true.
    pub stop: Option<&'a dyn Fn() -> bool>,
}

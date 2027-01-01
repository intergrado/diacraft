//! The memory a read may take, counted before it is taken.

use crate::{Error, Limits};

/// The memory a read may still take.
#[derive(Debug)]
pub(crate) struct Budget {
    left: usize,
}

impl Budget {
    pub(crate) fn new(limits: &Limits) -> Budget {
        Budget { left: limits.memory.min(Limits::MOST_MEMORY) }
    }

    pub(crate) fn left(&self) -> usize {
        self.left
    }

    /// Counts `bytes` as taken.
    pub(crate) fn take(&mut self, bytes: usize) -> Result<(), Error> {
        self.left = self.left.checked_sub(bytes).ok_or(Error::OutOfMemory)?;
        Ok(())
    }
}

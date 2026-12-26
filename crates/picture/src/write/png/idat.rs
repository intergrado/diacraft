//! The `IDAT` chunks of a PNG file, written as the compressed bytes come.

use std::io::{self, Write};

use crate::write::chunk;

/// The most compressed data of one `IDAT` chunk.
pub(super) const IDAT_BYTES: usize = 1 << 20;

/// Takes the compressed stream and puts it into the file as chunks of [`IDAT_BYTES`], the last one shorter. It holds one chunk's
/// data at most.
pub(super) struct Idat<'a> {
    file: &'a mut Vec<u8>,
    pending: Vec<u8>,
}

impl<'a> Idat<'a> {
    pub(super) fn new(file: &'a mut Vec<u8>) -> Self {
        Self { file, pending: Vec::with_capacity(IDAT_BYTES) }
    }

    /// Writes what is left as the last chunk.
    pub(super) fn finish(mut self) -> io::Result<()> {
        if self.pending.is_empty() { Ok(()) } else { self.push() }
    }

    fn push(&mut self) -> io::Result<()> {
        chunk::push(self.file, *b"IDAT", &self.pending).map_err(io::Error::other)?;
        self.pending.clear();
        Ok(())
    }
}

impl Write for Idat<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let room = IDAT_BYTES.saturating_sub(self.pending.len());
        let taken = bytes.get(..room).unwrap_or(bytes);
        self.pending.extend_from_slice(taken);
        if self.pending.len() >= IDAT_BYTES {
            self.push()?;
        }
        Ok(taken.len())
    }

    /// Nothing to do: a chunk is written when it is full, and the last one by [`Idat::finish`].
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/picture/src/write/png/idat/tests.rs"]
mod tests;

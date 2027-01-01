//! A connection that has until a set time, however slowly the bytes come.

use std::io::{Error, ErrorKind, Read, Write};
use std::time::{Duration, Instant};

use super::stream::Stream;

/// A connection that has until a set time: every read and every write gets what is left, never a fresh wait.
pub(super) struct Deadline<'a> {
    pub(super) stream: &'a Stream,
    pub(super) until: Instant,
}

impl Deadline<'_> {
    /// What is left, which is never nothing: a wait of zero means for ever to a socket.
    fn left(&self) -> std::io::Result<Duration> {
        let left = self.until.checked_duration_since(Instant::now()).filter(|left| !left.is_zero());
        left.ok_or_else(|| Error::new(ErrorKind::TimedOut, "the time is over"))
    }
}

impl Read for Deadline<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.stream.read_within(buf, self.left()?)
    }
}

impl Write for Deadline<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.stream.write_within(buf, self.left()?)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        // A socket keeps nothing back.
        Ok(())
    }
}

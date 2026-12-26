//! **Whether a file on the disk still holds the bytes the session read or wrote**: a save reads it once and compares, for a change that left its size and
//! modified time as they were.

use std::io::{ErrorKind, Read};
use std::path::Path;

use sha2::{Digest as _, Sha256};

use super::{OpenFile, open_without_waiting, readable};
use crate::file_access::{Access, verify_opened};

/// The bytes of a file that are read at a time.
const PIECE: usize = 64 * 1024;

thread_local! {
    /// How many bytes of files saves have compared in this thread, which a test holds a save to: the whole file once, or none of it.
    pub(super) static COMPARED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The SHA-256 of the bytes of a file that the session keeps no copy of: a draw.io file and a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ContentDigest([u8; 32]);

impl ContentDigest {
    /// The digest of `bytes`.
    fn of(bytes: &[u8]) -> ContentDigest {
        ContentDigest(Sha256::digest(bytes).into())
    }

    /// The digest of what `file` holds, read a piece at a time.
    fn of_reader(file: impl Read) -> std::io::Result<ContentDigest> {
        let mut hasher = Sha256::new();
        in_pieces(file, |piece| {
            hasher.update(piece);
            false
        })?;
        Ok(ContentDigest(hasher.finalize().into()))
    }
}

impl OpenFile {
    /// This file, of which no byte is kept: a later save compares the file on the disk with the digest of `written`.
    #[must_use]
    pub(crate) fn with_digest_of(mut self, written: &[u8]) -> OpenFile {
        self.digest = Some(ContentDigest::of(written));
        self
    }

    /// Whether the file at `path` holds other bytes than this one was read or written with, from one read of it that stops at the first piece that differs from the bytes held.
    /// `false` when it cannot be read now (locked, unreadable, outside the automation roots, gone), so that its size and time decide, and for a file in memory, which no other program writes.
    pub(crate) fn differs_on_disk(&self, path: &Path) -> bool {
        !crate::memfs::active() && self.compare_on_disk(path).unwrap_or(false)
    }

    /// Whether `now`, all the bytes of the file as a store holds them, are other than the ones this file was read or written with.
    pub(crate) fn differs_from(&self, now: &[u8]) -> bool {
        count_compared(now.len());
        match self.digest {
            Some(then) => then != ContentDigest::of(now),
            None => now != self.bytes(),
        }
    }

    /// [`OpenFile::differs_on_disk`] for a file that can be read, `None` for one that cannot.
    fn compare_on_disk(&self, path: &Path) -> Option<bool> {
        let real = readable(path).ok()?;
        // Looked at before it is opened, as a read is: a device or a pipe is not opened.
        if !std::fs::metadata(&real).ok()?.is_file() {
            return None;
        }
        let file = open_without_waiting(&real).ok()?;
        verify_opened(&file, &real, Access::Read).ok()?;
        if !file.metadata().ok()?.is_file() {
            return None;
        }
        match self.digest {
            // (One byte past the size the stamp holds is enough to tell a file that grew.)
            Some(then) => {
                let most = self.stamp.map_or(u64::MAX, |stamp| stamp.len.saturating_add(1));
                ContentDigest::of_reader(file.take(most)).ok().map(|now| now != then)
            }
            None => differs_from_bytes(file, self.bytes()).ok(),
        }
    }
}

/// Whether `file` holds other bytes than `held`: read a piece at a time, up to the first piece that differs.
fn differs_from_bytes(file: impl Read, held: &[u8]) -> std::io::Result<bool> {
    let mut rest = held;
    let stopped = in_pieces(file, |piece| match rest.split_at_checked(piece.len()) {
        Some((then, after)) if then == piece => {
            rest = after;
            false
        }
        _ => true,
    })?;
    // (A file that ended early holds less than was held.)
    Ok(stopped || !rest.is_empty())
}

/// Reads `file` a piece at a time and gives each to `stop`, which says whether to stop there; whether it did.
fn in_pieces(mut file: impl Read, mut stop: impl FnMut(&[u8]) -> bool) -> std::io::Result<bool> {
    let mut room = Vec::new();
    room.try_reserve_exact(PIECE).map_err(|_| std::io::Error::from(ErrorKind::OutOfMemory))?;
    room.resize(PIECE, 0);
    loop {
        let read = match file.read(&mut room) {
            Ok(0) => return Ok(false),
            Ok(read) => read,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        let piece = room.get(..read).ok_or_else(|| std::io::Error::from(ErrorKind::InvalidData))?;
        count_compared(piece.len());
        if stop(piece) {
            return Ok(true);
        }
    }
}

/// Counts `bytes` of a file compared with what the session holds.
fn count_compared(bytes: usize) {
    COMPARED.with(|compared| compared.set(compared.get().saturating_add(bytes as u64)));
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/file/content_digest/tests.rs"]
mod tests;

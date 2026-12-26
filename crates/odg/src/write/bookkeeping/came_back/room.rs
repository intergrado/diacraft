//! What a reader takes of a package beside what the file has: a save makes none that does not open, and refuses it before an entry is compressed.

use diacraft_container::Limits;

use super::super::follow::Followed;
use crate::package::Opened;
use crate::write::WriteError;

/// What a package has room for.
pub(super) struct Room {
    limits: Limits,
    entries: usize,
    bytes: u64,
}

impl Room {
    pub(super) fn of(opened: &Opened<'_>, followed: &Followed, limits: &Limits) -> Room {
        let held = opened.archive.entries();
        let added = followed.add.iter().map(|(_, bytes, _)| bytes.len() as u64);
        let used = held.iter().map(|entry| entry.size).chain(added).fold(0u64, u64::saturating_add);
        let entries = limits.max_parts.saturating_sub(held.len().saturating_add(followed.add.len()));
        Room { entries, bytes: limits.max_package_bytes.saturating_sub(used), limits: limits.clone() }
    }

    /// Takes the room of one entry of `len` bytes; an error for one past what a reader takes.
    pub(super) fn take(&mut self, len: u64) -> Result<(), WriteError> {
        let entries = WriteError::Limit { what: "entries a package may hold", max: self.limits.max_parts as u64 };
        self.entries = self.entries.checked_sub(1).ok_or(entries)?;
        let bytes = WriteError::Limit { what: "bytes in a package (uncompressed)", max: self.limits.max_package_bytes };
        self.bytes = self.bytes.checked_sub(len).ok_or(bytes)?;
        Ok(())
    }
}

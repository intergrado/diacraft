//! The write a save makes to the disk, as shipped: `craft-atomic`'s own.

use std::io;
use std::path::Path;

/// Writes `bytes` to `path` as one whole file.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    craft_atomic::atomic_write(path, bytes)
}

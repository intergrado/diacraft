//! The write a save makes to the disk, with folders that a test says the system does not confirm: a file written into one is in place, and the flush of its folder
//! fails, as on some network drives and mounted file systems.

use std::cell::RefCell;
use std::fs::{File, Metadata, Permissions};
use std::io;
use std::path::{Path, PathBuf};

use craft_atomic::{AtomicFs, NewFilePermissions, RealFs, RenameRetry};

thread_local! {
    /// The folders whose flush fails for the saves of this thread.
    static UNCONFIRMED: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
}

/// The real file system but for the flush of a folder, which fails.
struct NoFolderFlush;

impl AtomicFs for NoFolderFlush {
    fn create_new(&self, path: &Path, permissions: NewFilePermissions) -> io::Result<File> {
        RealFs.create_new(path, permissions)
    }

    fn create_new_keeping(&self, path: &Path, permissions: NewFilePermissions, keep: Option<&Metadata>) -> io::Result<File> {
        RealFs.create_new_keeping(path, permissions, keep)
    }

    fn sync(&self, file: &File) -> io::Result<()> {
        RealFs.sync(file)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        RealFs.rename(from, to)
    }

    fn hard_link(&self, from: &Path, to: &Path) -> io::Result<()> {
        RealFs.hard_link(from, to)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        RealFs.remove(path)
    }

    fn sync_dir(&self, _dir: &Path) -> io::Result<()> {
        Err(io::Error::other("the folder cannot be flushed"))
    }

    fn set_permissions(&self, file: &File, perms: Permissions) -> io::Result<()> {
        RealFs.set_permissions(file, perms)
    }

    #[cfg(unix)]
    fn set_group(&self, file: &File, gid: u32) -> io::Result<()> {
        RealFs.set_group(file, gid)
    }
}

/// From now on, a save of this thread into `folder` is in place and not confirmed on the disk.
pub fn leave_unconfirmed(folder: &Path) {
    UNCONFIRMED.with(|folders| folders.borrow_mut().push(real(folder)));
}

/// The system confirms `folder` again.
pub fn confirm(folder: &Path) {
    let folder = real(folder);
    UNCONFIRMED.with(|folders| folders.borrow_mut().retain(|held| *held != folder));
}

/// Writes `bytes` to `path` as one whole file, the folder of one that a test leaves unconfirmed not flushed.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let folder = path.parent().map(real);
    if UNCONFIRMED.with(|folders| folder.as_ref().is_some_and(|folder| folders.borrow().contains(folder))) {
        craft_atomic::atomic_write_custom(&NoFolderFlush, RenameRetry::platform(), path, bytes)
    } else {
        craft_atomic::atomic_write(path, bytes)
    }
}

/// `folder` as the file system names it, so that two spellings of one folder are one; as it is given when it cannot be asked.
fn real(folder: &Path) -> PathBuf {
    std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf())
}

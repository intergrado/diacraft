use super::*;

use std::fs::{File, Permissions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use craft_atomic::{AtomicFs, NewFilePermissions, RealFs, RenameRetry};

/// The real file system but for the flush of a folder, which fails.
struct NoFolderFlush;

/// A folder for one test, removed when it goes.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Scratch {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-prefs-written-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
}

impl AtomicFs for NoFolderFlush {
    fn create_new(&self, path: &Path, permissions: NewFilePermissions) -> io::Result<File> {
        RealFs.create_new(path, permissions)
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

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn a_write_that_was_confirmed_is_safe() {
    let dir = Scratch::new();
    let path = dir.0.join("a.bin");
    assert_eq!(landed(craft_atomic::atomic_write(&path, b"one")).unwrap(), Landed::Safe);
    written(craft_atomic::atomic_write(&path, b"two")).unwrap();
}

#[test]
fn a_write_in_place_whose_folder_was_not_confirmed_is_done_and_unconfirmed() {
    let dir = Scratch::new();
    let path = dir.0.join("a.bin");
    let write = |bytes: &[u8]| craft_atomic::atomic_write_custom(&NoFolderFlush, RenameRetry::platform(), &path, bytes);
    assert_eq!(landed(write(b"one")).unwrap(), Landed::Unconfirmed);
    assert_eq!(std::fs::read(&path).unwrap(), b"one", "the file holds the new bytes");
    written(write(b"two")).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"two", "and every other caller takes it as written");
}

#[test]
fn a_write_that_did_not_happen_stays_an_error() {
    let dir = Scratch::new();
    let path = dir.0.join("no-such-folder/a.bin");
    let error = landed(craft_atomic::atomic_write(&path, b"one")).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert_eq!(written(craft_atomic::atomic_write(&path, b"one")).unwrap_err().kind(), io::ErrorKind::NotFound);
}

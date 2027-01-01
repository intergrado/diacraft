//! The file lock that says which start's window takes the files.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;

/// The file in the settings folder. It stays there: only the lock on it says that a window runs.
const FILE: &str = "instance.lock";

/// The lock, taken or not. The system lets go of it when the process ends, however it ends.
pub(super) struct Lock {
    file: File,
}

impl Lock {
    /// Opens the lock of the settings folder `folder`, which is made if it is missing. It is not taken yet.
    pub(super) fn open(folder: &Path) -> Result<Lock, String> {
        std::fs::create_dir_all(folder).map_err(|e| format!("{} cannot be made: {e}", folder.display()))?;
        let path = folder.join(FILE);
        let opened = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&path);
        opened.map(|file| Lock { file }).map_err(|e| format!("{} cannot be opened: {e}", path.display()))
    }

    /// Takes the lock if nobody holds it. → whether this process has it now.
    pub(super) fn try_take(&self) -> Result<bool, String> {
        match self.file.try_lock() {
            Ok(()) => Ok(true),
            Err(TryLockError::WouldBlock) => Ok(false),
            Err(TryLockError::Error(e)) => Err(format!("this folder takes no locks: {e}")),
        }
    }

    /// Lets go of the lock now, and not when the system comes to it.
    pub(super) fn release(self) {
        if let Err(e) = self.file.unlock() {
            log::warn!("the lock of the window that takes the files stays until this program ends: {e}");
        }
    }
}

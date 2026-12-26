//! A recovery copy that its drawing has let go of, on its way off the disk: it is marked retired, and then taken away.

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::store::{self, Record, Slot};

/// A recovery copy that its drawing has let go of. It holds the lock of the copy's folder until it is taken away, so that no other window offers it meanwhile.
pub(super) struct Retirement {
    /// The folder of the copy in the store.
    folder: PathBuf,
    held: Held,
}

/// What of the store a retired copy is.
enum Held {
    /// The copy the window wrote of the drawing.
    Written(Slot),
    /// The copy the drawing was opened from, and its lease.
    Opened(Record, File),
}

impl Retirement {
    pub(super) fn of_slot(slot: Slot) -> Retirement {
        Retirement { folder: slot.path().to_path_buf(), held: Held::Written(slot) }
    }

    /// `None` for a record that names no folder.
    pub(super) fn of_opened(record: Record, lease: File) -> Option<Retirement> {
        let folder = record.drawing.parent()?.to_path_buf();
        Some(Retirement { folder, held: Held::Opened(record, lease) })
    }

    pub(super) fn folder(&self) -> &Path {
        &self.folder
    }

    /// Takes the marked copy off the disk, waiting for the store's lock for `bound` at most. One that is still locked then stays marked, and the next start takes it away without offering it.
    pub(super) fn take_away(self, bound: Duration) -> io::Result<()> {
        match self.held {
            Held::Written(slot) => slot.purge_within(bound),
            Held::Opened(record, lease) => {
                // The marker keeps the copy from being offered once the lease is let go.
                store::let_go(lease);
                let root = self.folder.parent().ok_or_else(|| io::Error::other("an invalid recovery slot"))?;
                store::discard_within(root, &record, bound)
            }
        }
    }
}

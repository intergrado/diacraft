//! The masters of a stencil most recently read, kept within two bounds.

use std::sync::Arc;

use super::MasterRead;

/// The most parsed masters a stencil keeps.
pub const CACHED_MASTERS: usize = 32;

/// The most bytes the kept masters may be together: the model of each, and the pictures it shows.
pub const CACHED_BYTES: u64 = 16 * 1024 * 1024;

/// What the cache of a stencil holds now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheUse {
    /// How many parsed masters.
    pub masters: usize,
    /// Their bytes, of model and of pictures.
    pub bytes: u64,
}

/// A master that is kept.
struct Kept {
    position: usize,
    bytes: u64,
    read: Arc<MasterRead>,
}

/// The masters most recently read.
#[derive(Default)]
pub(super) struct Cache {
    /// The most recently used last.
    kept: Vec<Kept>,
    bytes: u64,
}

impl Cache {
    /// The master at `position`, if it is kept: it is then the most recently used.
    pub(super) fn get(&mut self, position: usize) -> Option<Arc<MasterRead>> {
        let at = self.kept.iter().position(|kept| kept.position == position)?;
        let kept = self.kept.remove(at);
        let read = Arc::clone(&kept.read);
        self.kept.push(kept);
        Some(read)
    }

    /// Keeps the master at `position`, of `bytes`, and lets go of those used longest ago while there are more than the bounds allow. One that alone is larger is not kept, and puts none out.
    pub(super) fn put(&mut self, position: usize, bytes: u64, read: &Arc<MasterRead>) {
        if bytes > CACHED_BYTES || self.kept.iter().any(|kept| kept.position == position) {
            return;
        }
        self.bytes = self.bytes.saturating_add(bytes);
        self.kept.push(Kept { position, bytes, read: Arc::clone(read) });
        // Each turn takes one out, and there is at least the one just put in, which is within both bounds by itself.
        while self.kept.len() > CACHED_MASTERS || self.bytes > CACHED_BYTES {
            let out = self.kept.remove(0);
            self.bytes = self.bytes.saturating_sub(out.bytes);
        }
    }

    pub(super) fn holds(&self) -> CacheUse {
        CacheUse { masters: self.kept.len(), bytes: self.bytes }
    }
}

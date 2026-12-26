//! The file of an open stencil that reads a master when it is asked for.

use std::sync::Arc;

use diacraft_doc::{Document, SharedVec};
use diacraft_native::LazyPackage;
use diacraft_vsdx::LazyStencil;

use super::read_master::ReadMaster;

/// The file of an open stencil that reads a master when it is asked for: a `.diacraft-stencil`, or a `.vssx` or `.vssm`. Each keeps the file's bytes and the masters last used, and an open
/// has read every part once, so a master that cannot be read here is one whose part is damaged after all or past the memory there is.
#[derive(Debug)]
pub(crate) enum LazyFile {
    Native(Box<LazyPackage>),
    Vsdx(Box<LazyStencil>),
}

impl LazyFile {
    /// The document of the file with its masters' rows and no shape of them.
    pub(crate) fn skeleton(&self) -> &Document {
        match self {
            LazyFile::Native(file) => file.skeleton(),
            LazyFile::Vsdx(file) => file.skeleton(),
        }
    }

    /// The master at `position` of the file: the kept one, or its part read now.
    ///
    /// # Errors
    /// In words: the part could not be read.
    pub(super) fn read(&self, position: usize) -> Result<ReadMaster, String> {
        let unreadable = |why: &dyn std::fmt::Display| format!(crate::said!("the master could not be read from the stencil file: {why}"), why = &why);
        match self {
            LazyFile::Native(file) => file.master_beside(position).map(ReadMaster::native).map_err(|e| unreadable(&e)),
            LazyFile::Vsdx(file) => file.master_read(position).map(ReadMaster::vsdx).map_err(|e| unreadable(&e)),
        }
    }

    /// The bytes the master at `position` was when the open read it; 0 where the open read none.
    pub(super) fn master_bytes(&self, position: usize) -> u64 {
        match self {
            LazyFile::Native(file) => file.master_bytes(position),
            LazyFile::Vsdx(file) => file.master_bytes(position),
        }
    }

    /// The most bytes the kept masters take between them: a larger master is read each time it is asked for.
    pub(super) fn most_kept(&self) -> u64 {
        match self {
            LazyFile::Native(_) => diacraft_native::CACHED_BYTES,
            LazyFile::Vsdx(_) => diacraft_vsdx::CACHED_BYTES,
        }
    }

    /// The bytes the kept masters take.
    pub(super) fn kept_bytes(&self) -> u64 {
        match self {
            LazyFile::Native(file) => file.cached().bytes,
            LazyFile::Vsdx(file) => file.cached().bytes,
        }
    }

    /// How many master parts have been inflated, the ones the open read counted.
    pub(super) fn masters_inflated(&self) -> u64 {
        match self {
            LazyFile::Native(file) => file.masters_inflated(),
            LazyFile::Vsdx(file) => file.masters_inflated(),
        }
    }

    /// The document a whole read of the file makes, with `masters` for all its masters.
    pub(super) fn document_of(&self, masters: Vec<ReadMaster>) -> Document {
        let mut document = self.skeleton().clone();
        let mut rels = Vec::new();
        for read in &masters {
            read.add_beside(&mut rels, &mut document.stand_ins);
        }
        if !rels.is_empty() {
            Arc::make_mut(document.vsdx.get_or_insert_with(Arc::default)).rels.extend(rels);
        }
        document.masters = SharedVec::from_vec(masters.into_iter().map(|read| read.master).collect());
        document
    }
}

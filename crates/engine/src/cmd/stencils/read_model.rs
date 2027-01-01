//! What a stencil's reader gave of its masters: the file and the listing.

use std::path::PathBuf;

use crate::stencil::{LazyFile, Listing, ModelCost, OpenedStencil};

/// The masters a reader gave: the file, which reads one when it is asked for, and the listing made as each was read once.
pub(super) struct ReadModel {
    file: LazyFile,
    listing: Box<Listing>,
}

impl ReadModel {
    pub(super) fn new(file: LazyFile, listing: Box<Listing>) -> ReadModel {
        ReadModel { file, listing }
    }

    pub(super) fn opened(self, id: String, name: String, canonical: Option<PathBuf>, size: u64, cost: ModelCost) -> OpenedStencil {
        OpenedStencil::lazy(id, name, canonical, size, cost, self.file, *self.listing)
    }
}

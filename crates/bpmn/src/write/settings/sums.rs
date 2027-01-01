//! How much the settings and the details of a file add up to, each sum held to its limit.

use super::Added;
use crate::limits::{KeepLimits, MAX_DECLARATIONS, MAX_FILE_BYTES};
use crate::model::Measure;

/// What those that are taken so far add up to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Sums {
    /// How large they are in the drawing.
    pub(super) size: Measure,
    /// Their bytes, as they stand in the file.
    pub(super) bytes: usize,
    /// The bytes of the whole file.
    pub(super) file: usize,
    /// The declarations of the whole file.
    pub(super) declarations: usize,
}

impl Sums {
    /// The sums with `added`, which brings `at_root` bytes of declarations to the root. `None` when one is past its limit.
    pub(super) fn with(self, added: &Added, at_root: usize, limits: &KeepLimits) -> Option<Sums> {
        let size = self.size.with(added.size, limits)?;
        let more = added.bytes.saturating_add(at_root);
        let file = self.file.saturating_add(more).saturating_add(added.around);
        let (bytes, declarations) = (self.bytes.saturating_add(more), self.declarations.saturating_add(added.declarations));
        let fits = bytes <= limits.written && file <= MAX_FILE_BYTES && declarations <= MAX_DECLARATIONS;
        fits.then_some(Sums { size, bytes, file, declarations })
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/bpmn/src/write/settings/sums/kani_proofs.rs"]
mod kani_proofs;

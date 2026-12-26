//! A flat document that lacks the declaration of DiaCraft's prefix, as the save of an edit takes it.

use std::borrow::Cow;

use super::super::parts::own_prefix;
use super::flat_fingerprint;
use crate::write::WriteError;
use crate::{OriginalPackage, ReadReport, ShapeIndex};

/// A flat document that lacks the declaration of DiaCraft's prefix, with it on its root, and the index that goes with those bytes.
pub(super) struct Whole {
    bytes: Vec<u8>,
    index: ShapeIndex,
}

impl Whole {
    /// The document `original`, which reads as `report` says; `None` for one that lacks nothing.
    pub(super) fn of(original: &OriginalPackage<'_>, report: &ReadReport) -> Result<Option<Whole>, WriteError> {
        if report.undeclared.is_empty() {
            return Ok(None);
        }
        let bytes = own_prefix::declared(Cow::Borrowed(original.bytes))?.into_owned();
        let index = original.index.clone().with_fingerprint(flat_fingerprint(&bytes));
        Ok(Some(Whole { bytes, index }))
    }

    pub(super) fn original(&self) -> OriginalPackage<'_> {
        OriginalPackage { bytes: &self.bytes, index: &self.index }
    }
}

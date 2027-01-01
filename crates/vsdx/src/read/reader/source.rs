//! Where a read takes the bytes of the parts from: a package that holds them all, or one that inflates a part when it is asked for.

use std::cell::RefCell;

use diacraft_opc::{OpcError, PackageOnDemand};

use super::{PartBytes, Reader};
use crate::error::{LimitKind, VsdxError};

/// Where a read takes the bytes of the parts from. The names, the content types and the warnings are `Reader::pkg`'s either way.
#[derive(Default)]
pub(crate) struct Source<'p> {
    /// The package that inflates a part when it is asked for; `None` where `Reader::pkg` holds the bytes.
    on_demand: Option<&'p PackageOnDemand>,
    /// The first part that did not inflate. A whole read refuses the package for it before it looks at a part, so it is the answer of the read whatever the reader made of a part that seemed
    /// not to be there ([`Reader::answer`]).
    failure: RefCell<Option<OpcError>>,
}

impl<'p> Source<'p> {
    pub(super) fn of(on_demand: &'p PackageOnDemand) -> Source<'p> {
        Source { on_demand: Some(on_demand), failure: RefCell::default() }
    }
}

impl<'p> Reader<'p> {
    /// The bytes of a part, if it exists. After a part that did not inflate there are none for any: the read is over but for its answer.
    pub(crate) fn bytes_of(&self, name: &str) -> Option<PartBytes<'p>> {
        let Some(on_demand) = self.source.on_demand else { return self.pkg.part(name).map(PartBytes::Held) };
        let mut failure = self.source.failure.borrow_mut();
        if failure.is_some() {
            return None;
        }
        match on_demand.part(name) {
            Ok(bytes) => bytes.map(PartBytes::Inflated),
            Err(error) => {
                *failure = Some(error);
                None
            }
        }
    }

    /// Whether the package has the part `name`: nothing is inflated to say so.
    pub(crate) fn has_part(&self, name: &str) -> bool {
        self.pkg.name_of(name).is_some()
    }

    /// The length of the part `name`, as the archive states it (a part that inflates is as long); 0 for a part the package does not have.
    pub(crate) fn len_of(&self, name: &str) -> usize {
        match self.source.on_demand {
            Some(on_demand) => on_demand.size_of(name).map_or(0, |size| usize::try_from(size).unwrap_or(usize::MAX)),
            None => self.pkg.part(name).map_or(0, <[u8]>::len),
        }
    }

    /// The answer of a read that gave `read`: the part that did not inflate, where there is one; and **a refusal for memory says the budget of the read**, whichever of the charges made it (the pool
    /// is what is left of it).
    pub(crate) fn answer<T>(&self, read: Result<T, VsdxError>) -> Result<T, VsdxError> {
        if let Some(failure) = self.source.failure.borrow_mut().take() {
            return Err(VsdxError::Package(failure));
        }
        read.map_err(|error| match error {
            VsdxError::Limit { kind: LimitKind::Memory, .. } => VsdxError::Limit { kind: LimitKind::Memory, max: self.limits.max_memory },
            other => other,
        })
    }
}

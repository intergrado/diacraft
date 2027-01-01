//! The bytes of one part, for as long as a phase of the read looks at them.

use std::ops::Deref;

/// The bytes of one part, for as long as a phase of the read looks at them: the package's own, or a copy inflated for the asking.
pub(crate) enum PartBytes<'p> {
    Held(&'p [u8]),
    Inflated(Vec<u8>),
}

impl Deref for PartBytes<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            PartBytes::Held(bytes) => bytes,
            PartBytes::Inflated(bytes) => bytes,
        }
    }
}

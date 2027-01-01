//! The original a save splices into: a package opened, or a flat document's bytes.

use super::super::super::super::{WriteError, WriteWork};
use crate::package::Opened;
use crate::write::splice::package::parts::{own_prefix, package_part};
use std::borrow::Cow;

/// The original a save splices into: a package opened, or a flat document's bytes.
pub(crate) enum Source<'s, 'o> {
    Package(&'s mut Opened<'o>),
    Flat(&'s [u8]),
}

impl<'s> Source<'s, '_> {
    /// Whether the original is a flat document.
    pub(crate) fn is_flat(&self) -> bool {
        matches!(self, Source::Flat(_))
    }

    /// The bytes of `content.xml` or `styles.xml`, inflated for a package and borrowed for a flat document, which is both; `None` when the package has no such
    /// part. A part of a package that lacks the declaration of DiaCraft's prefix is given with it ([`own_prefix::declared`]), so that a splice of it is one of a part that every program reads; a flat
    /// document is given to the save so.
    pub(crate) fn part(&mut self, name: &str, work: &mut WriteWork) -> Result<Option<Cow<'s, [u8]>>, WriteError> {
        match self {
            Source::Package(opened) => {
                let lacks_ours = work.undeclared.iter().any(|part| part == name);
                let part = package_part(opened, name, work)?;
                if lacks_ours { part.map(own_prefix::declared).transpose() } else { Ok(part) }
            }
            Source::Flat(bytes) => Ok(Some(Cow::Borrowed(*bytes))),
        }
    }
}

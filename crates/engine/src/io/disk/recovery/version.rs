//! Which state of a document, and of its master windows with changes, a recovery copy holds.

use std::sync::Weak;

use diacraft_doc::Document;

/// Which state of a document a recovery copy holds: the version of the document, then the version of each of its master windows that has changes, in the order they were opened. It keeps no
/// document alive, and two are compared by the documents they name. The default is the version of nothing.
#[derive(Clone, Debug, Default)]
pub struct Version(Vec<Weak<Document>>);

impl Version {
    /// Whether both name the same documents, in the same order. An edit and its undo can make a version what it was.
    pub fn is(&self, other: &Version) -> bool {
        self.0.len() == other.0.len() && self.0.iter().zip(&other.0).all(|(one, two)| one.ptr_eq(two))
    }
}

impl FromIterator<Weak<Document>> for Version {
    fn from_iter<T: IntoIterator<Item = Weak<Document>>>(documents: T) -> Version {
        Version(documents.into_iter().collect())
    }
}

impl From<Weak<Document>> for Version {
    /// The version of a document with no master window that has changes.
    fn from(document: Weak<Document>) -> Version {
        Version(vec![document])
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/recovery/version/tests.rs"]
mod tests;

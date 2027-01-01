//! Which state of a document, and of its master windows with changes, a recovery copy holds.

use std::any::Any;
use std::sync::Weak;

use diacraft_doc::Document;

/// Which state of a document a recovery copy holds: the version of the document, then the version of each of its master windows that has changes, in the order they were opened, and what a window
/// holds beside them and has not sent ([`Version::with_words`]). It keeps none of them alive, and two are compared by what they name. The default is the version of nothing.
#[derive(Clone, Debug, Default)]
pub struct Version {
    documents: Vec<Weak<Document>>,
    words: Option<Weak<dyn Any + Send + Sync>>,
}

impl Version {
    /// Whether both name the same documents, in the same order, and the same words. An edit and its undo can make a version what it was.
    pub fn is(&self, other: &Version) -> bool {
        let documents =
            self.documents.len() == other.documents.len() && self.documents.iter().zip(&other.documents).all(|(one, two)| one.ptr_eq(two));
        documents
            && match (&self.words, &other.words) {
                (None, None) => true,
                (Some(one), Some(two)) => one.ptr_eq(two),
                _ => false,
            }
    }

    /// This version with `words`, the state of the words a window holds and has not sent to the document: a copy that holds the document with them differs from one of the document alone, and
    /// from one with other words.
    #[must_use]
    pub fn with_words(self, words: Weak<dyn Any + Send + Sync>) -> Version {
        Version { words: Some(words), ..self }
    }
}

impl FromIterator<Weak<Document>> for Version {
    fn from_iter<T: IntoIterator<Item = Weak<Document>>>(documents: T) -> Version {
        Version { documents: documents.into_iter().collect(), words: None }
    }
}

impl From<Weak<Document>> for Version {
    /// The version of a document with no master window that has changes.
    fn from(document: Weak<Document>) -> Version {
        Version { documents: vec![document], words: None }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/recovery/version/tests.rs"]
mod tests;

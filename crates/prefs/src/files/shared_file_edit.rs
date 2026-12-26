//! A change of a file that the code which owns the file's format makes, under the file's lock.

use std::sync::Arc;

use super::{Edit, PrefsError};

/// A change that a host is to make of a file: what the code above this crate, which knows the file's format, does to its bytes ([`FileEdit`]). It is shared, so that
/// the [`crate::ProfileChange`] that carries it can be cloned and kept until the host saves it; two are equal when they are the same change.
#[derive(Clone, Debug)]
pub struct SharedFileEdit(pub Arc<dyn FileEdit>);

/// What a change makes of a file's bytes. It is made while the host holds the file's lock, so that two programs' changes of one file are both kept.
pub trait FileEdit: std::fmt::Debug + Send + Sync {
    /// The file's next state, from its bytes now (`None` when there is no file).
    ///
    /// # Errors
    ///
    /// A refusal, in words, after which nothing is written.
    fn edit(&self, old: Option<Vec<u8>>) -> Result<Edit, PrefsError>;
}

impl PartialEq for SharedFileEdit {
    fn eq(&self, other: &SharedFileEdit) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for SharedFileEdit {}

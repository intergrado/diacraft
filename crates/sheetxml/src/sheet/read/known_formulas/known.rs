//! A formula of the table, found by its text.

use std::borrow::Borrow;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use diacraft_formula::Formula;

/// A formula of the table, found by its text.
pub(super) struct Known(pub(super) Arc<Formula>);

impl Borrow<str> for Known {
    fn borrow(&self) -> &str {
        &self.0.source
    }
}

impl Hash for Known {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.source.hash(state);
    }
}

impl PartialEq for Known {
    fn eq(&self, other: &Known) -> bool {
        self.0.source == other.0.source
    }
}

impl Eq for Known {}

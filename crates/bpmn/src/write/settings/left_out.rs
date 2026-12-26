//! The holders of a part that no element of the file gets.

use std::collections::HashSet;

use super::given::Given;
use crate::write::model::Key;

/// The holders of a part that no element gets: of the settings of other programs in one, and of the details in one.
#[derive(Default)]
pub(in crate::write) struct LeftOut {
    pub(in crate::write) settings: HashSet<Key>,
    pub(in crate::write) details: HashSet<Key>,
}

impl LeftOut {
    pub(super) fn add(&mut self, given: Given<'_>) {
        let part = given.part;
        if part.details.is_some() {
            self.details.insert(given.holder);
        }
        if part.details.is_none() || !part.attributes.is_empty() || !part.content.is_empty() {
            self.settings.insert(given.holder);
        }
    }
}

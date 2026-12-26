//! What becomes of the entries of one scenario, asked before anything changes.

use crate::edit::Fate;

/// What becomes of the entries of one scenario.
#[derive(Default)]
pub(super) struct Plan {
    /// For each entry in turn its new name, `None` for one that goes, and the names of its copies.
    pub(super) entries: Vec<(Option<String>, Vec<String>)>,
    /// Whether an entry goes, comes or has another name.
    pub(super) changes: bool,
    /// Whether an entry goes or comes.
    pub(super) moves: bool,
}

impl Plan {
    /// Adds what `fate` does to the entry of `element`. → how many copies it makes.
    pub(super) fn add(&mut self, element: &str, fate: Fate) -> usize {
        let (name, copies) = match fate {
            Fate::Keep => (Some(element.to_owned()), Vec::new()),
            Fate::Drop => (None, Vec::new()),
            Fate::Also(copies) => (Some(element.to_owned()), copies),
            Fate::To(names) => {
                let mut names = names.into_iter();
                (names.next(), names.collect())
            }
        };
        self.moves |= name.is_none() || !copies.is_empty();
        self.changes |= self.moves || name.as_deref() != Some(element);
        let count = copies.len();
        self.entries.push((name, copies));
        count
    }
}

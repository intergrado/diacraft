//! An entry of the index made by a read that skipped shapes, completed with what the entry of an earlier read says of them.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_sort::SharedSort as _;

use super::PageShapes;

impl PageShapes {
    /// This entry with what `held` says of the shapes whose `ID`s are in `skipped`: the facts that only a whole shape tells ([`crate::read::scope::Scope::Skip`]). `held` is the entry that a read of
    /// the same page made, and both number the elements alike. What this entry says of a shape itself stands.
    pub(crate) fn with_skipped_from(mut self, held: &PageShapes, skipped: &HashSet<u32>) -> PageShapes {
        let elements: HashSet<u32> = skipped.iter().filter_map(|id| held.ordinal(*id)).collect();
        self.marked_groups.extend(held.marked_groups.intersection(&elements));
        self.tier2.extend(held.tier2.intersection(skipped));
        for (key, source) in held.shape_colour_formulas.iter().filter(|((id, _), _)| skipped.contains(id)) {
            self.shape_colour_formulas.entry(*key).or_insert_with(|| Arc::clone(source));
        }
        for (id, rows) in held.run_colour_rows.iter().filter(|(id, _)| skipped.contains(*id)) {
            self.run_colour_rows.entry(*id).or_insert_with(|| Arc::clone(rows));
        }
        for (id, keys) in held.stale.iter().filter(|(id, _)| skipped.contains(*id)) {
            self.stale.entry(*id).or_insert_with(|| keys.clone());
        }
        for (id, words) in held.face_words.iter().filter(|(id, _)| skipped.contains(*id)) {
            self.face_words.entry(*id).or_insert(*words);
        }
        self.keep_markup_words(held, skipped);
        for id in skipped {
            if let Some(natives) = held.natives(*id) {
                self.note_natives(*id, natives);
            }
        }
        let told: HashSet<u32> = self.stale_links.iter().map(|(id, _)| *id).collect();
        self.stale_links.extend(held.stale_links.iter().filter(|(id, _)| skipped.contains(id) && !told.contains(id)));
        let ordinals = &self.ordinals;
        self.stale_links.shared_sort_by_key(|(id, _)| ordinals.get(id).copied());
        self
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/index/page_shapes/skipped/tests.rs"]
mod tests;

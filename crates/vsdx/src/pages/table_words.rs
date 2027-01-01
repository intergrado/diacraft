//! **A table of an `.odg` stays the table of its file where a save numbers the rows of its words otherwise.**
//!
//! The group of such a table holds a stamp of the words of its cells, and a later save into an `.odg` writes the table that the file had as long as the stamp is right ([`TableMark`]). The marks and
//! the rows of the words are in the stamp. A writer that gives them other numbers, and each character the look it had, changes no word: the stamp is made again, where it was right before.

use std::sync::Arc;

use diacraft_doc::{Document, HeldGroup, Shape, Stamp, TableMark, words_stamp};

use crate::pages::follow::each_shape;
use crate::pages::place::{shape_at, shape_mut};

/// Stamps the words of the tables on the pages of `out` again. `given` is the drawing that `out` was copied from, whose pages and shapes stand in the same places and whose words say the same.
pub(super) fn stamped_again(given: &Document, out: &mut Document) {
    for (place, page) in given.pages.iter().enumerate() {
        let Some(written) = out.pages.get(place).filter(|written| !Arc::ptr_eq(written, page)).cloned() else { continue };
        let mut tables: Vec<(Vec<u32>, Stamp)> = Vec::new();
        each_shape(&page.shapes, |path, shape| {
            let Some(mark) = shape.ext.get().and_then(|data| TableMark::of(&data.odf)) else { return };
            let Some(now) = shape_at(&written.shapes, path) else { return };
            // A stamp that is wrong says that another program changed the words, and stays wrong.
            if !std::ptr::eq(now, shape) && mark.words == words_of(shape) {
                let words = words_of(now);
                if words != mark.words {
                    tables.push((path.to_vec(), words));
                }
            }
        });
        for (path, words) in tables {
            let Some(table) = out.pages.get_mut(place).and_then(|page| shape_mut(&mut Arc::make_mut(page).shapes, &path)) else { continue };
            // (The value with the stamp of the words has no attribute, and the one with the tracks has.)
            let mut held = table.ext.make_mut().odf.held.iter_mut();
            if let Some(value) = held.find(|held| held.group == HeldGroup::Table && held.attrs.is_empty()) {
                value.stamp = Some(words);
            }
        }
    }
}

fn words_of(table: &Shape) -> Stamp {
    words_stamp(table.children.iter().map(|member| &**member))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/pages/table_words/tests.rs"]
mod tests;

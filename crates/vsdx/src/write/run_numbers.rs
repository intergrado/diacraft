//! The numbers that a save gives the runs of the texts (`pages/text_runs.rs`), and the save without them where a file cannot take them.

use std::cell::Cell;

use diacraft_doc::Document;
use diacraft_doc::lang::{Tag, fallback_language, stated_language};
use diacraft_doc::whole_row::Unsaid;
use diacraft_opc::Package;

use super::plan::document::root_names_the_default_face;
use super::{R, WriteError, Written};
use crate::pages::fit_for_readers;
use crate::pages::text_runs::text_runs;

/// Whether a save gives the runs numbers, and whether it gave any.
#[derive(Debug, Default)]
pub(super) struct RunNumbers {
    gives: bool,
    gave: Cell<bool>,
}

impl RunNumbers {
    /// The drawing `doc` with its runs numbered, or `None` when they are, or the save gives none. `file` is the one that is saved into, with the drawing it reads as, and `language` the one that a drawing
    /// that states none is taken to be in.
    pub(super) fn fit(&self, doc: &Document, file: Option<(&Document, &Package)>, language: Option<&Tag>) -> Option<Document> {
        let numbered = self.gives.then(|| numbered(doc, file, language)).flatten()?;
        self.gave.set(true);
        Some(numbered)
    }

    /// The drawing `doc` as a save into a file writes its shapes, or `None` when they are so: with **the numbers of the runs** in each shape that the file `package`, which reads as `held`, does not hold as
    /// it is, and then as [`fit_for_readers`] has them.
    pub(super) fn fit_for_readers(&self, doc: &Document, (held, package): (&Document, &Package), language: Option<&Tag>) -> Option<Document> {
        let numbered = self.fit(doc, Some((held, package)), language);
        fit_for_readers(numbered.as_ref().unwrap_or(doc), Some(held)).or(numbered)
    }
}

/// `doc` with its runs numbered, or `None` when they are.
pub(super) fn numbered(doc: &Document, file: Option<(&Document, &Package)>, language: Option<&Tag>) -> Option<Document> {
    let language = stated_language(doc).or_else(|| language.cloned()).unwrap_or_else(fallback_language);
    // (The root of a file that is saved into stays as it is, whatever the drawing in the window knows of it.)
    text_runs(doc, file.map(|(held, _)| held), || match file {
        Some((_, package)) => Unsaid::under_a_root(root_names_the_default_face(package), language.as_str()),
        None => Unsaid::of(doc, language.as_str()),
    })
}

/// Saves by `save` with the runs numbered. **A drawing is never refused for its numbers**: the rows they take make a page larger than it was, and where the file cannot take that, or there is no room to check
/// it, the save is made again with the numbers that the drawing has.
pub(super) fn saved(save: impl Fn(&RunNumbers) -> R<Written>) -> R<Written> {
    let numbers = RunNumbers { gives: true, gave: Cell::new(false) };
    match save(&numbers) {
        Err(WriteError::Limit(_) | WriteError::Unsupported(_) | WriteError::Mismatch(_) | WriteError::Original(_)) if numbers.gave.get() => {
            save(&RunNumbers::default())
        }
        done => done,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/write/run_numbers/tests.rs"]
mod tests;

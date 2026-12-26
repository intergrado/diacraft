//! Stands in for the reading of a drawing's elements, so that a test drives the commands with the plain values of a file that it makes; and makes the file of a drawing with no command.

use std::cell::Cell;

use diacraft_bpmn::write::model::File;
use diacraft_doc::Document;

use super::{Choice, Pages, make};
use crate::bpmnfile::written::Told;

thread_local! {
    static ELEMENTS: Cell<Option<Elements>> = const { Cell::new(None) };
}

/// Puts back what stood in the place before, however the run ended.
struct Held(Option<Elements>);

/// Makes the file of plain values of the pages of a drawing with these ids, in the order of the tabs, and says what it left out.
pub type Elements = fn(&Document, &[u32], &mut Told) -> File;

impl Drop for Held {
    fn drop(&mut self) {
        ELEMENTS.with(|held| held.set(self.0));
    }
}

/// Runs `run` with `elements` in the place of the reading of the drawing's elements, on this thread.
pub fn with_elements<T>(elements: Elements, run: impl FnOnce() -> T) -> T {
    let _held = Held(ELEMENTS.with(|held| held.replace(Some(elements))));
    run()
}

/// The BPMN file of all of `doc` with its Shape Data and its simulation, made in memory as a save makes it.
///
/// # Errors
/// The words of the refusal.
pub fn file_of(doc: &Document) -> Result<Vec<u8>, String> {
    let choice = Choice { pages: Pages::All, simulation: true, details: true };
    make(doc, &choice).map(|made| made.bytes).map_err(|problem| problem.message)
}

pub(super) fn elements(doc: &Document, pages: &Pages, told: &mut Told) -> Option<File> {
    ELEMENTS.with(Cell::get).map(|elements| {
        let asked: Vec<u32> = match pages {
            Pages::All => doc.pages.iter().filter(|page| !page.background).map(|page| page.id).collect(),
            Pages::These(ids) => ids.clone(),
        };
        elements(doc, &asked, told)
    })
}

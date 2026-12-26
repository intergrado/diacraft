//! What a drawing holds, taken apart by its pages and masters: for a caller that holds one of them, or a run of its shapes, at a time.

use std::sync::Arc;

use diacraft_doc::{Document, Page, ShapeList};

use super::{WALKS, Way, Weigh};

/// What a drawing holds, in bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeldByPart {
    /// All of it, each allocation once.
    pub whole: u64,
    /// All of it but the shapes of its pages and masters.
    pub but_shapes: u64,
    /// How much of the whole is characters: of texts, of formulas, and of the values and names of cells.
    pub chars: u64,
    /// For each page, and then each master, the most that the shapes which a caller holds at a time hold by themselves: all of the page's, or a run of them.
    pub at_once: Vec<u64>,
}

/// What `doc` holds, by its pages and masters ([`HeldByPart`]), counted as [`super::held_bytes_of`] counts it. `run_of` says how many shapes of a page (by its place among the pages and then the
/// masters) a caller holds at a time; `None` for all of them.
#[must_use]
pub fn held_by_part(doc: &Document, run_of: impl Fn(usize) -> Option<usize>) -> HeldByPart {
    WALKS.with(|c| c.set(c.get().saturating_add(1)));
    let mut w = Weigh::new(Way::Held, u64::MAX);
    // (What is walked is kept to the end of the walk, which knows an allocation by its address.)
    let heads = without_shapes(doc);
    w.document(&heads, None);
    let but_shapes = w.total;
    let lists = doc.pages.iter().map(|page| &page.shapes).chain(doc.masters.iter().map(|master| &master.shapes));
    let parts: Vec<Vec<Document>> = lists.enumerate().map(|(at, shapes)| runs_of(shapes, run_of(at))).collect();
    let mut at_once = Vec::with_capacity(parts.len());
    for part in &parts {
        at_once.push(part.iter().map(alone).max().unwrap_or(0));
        for run in part {
            w.document(run, None);
        }
    }
    HeldByPart { whole: w.total, but_shapes, chars: w.chars, at_once }
}

/// `doc` with no shape on any page or master.
#[must_use]
pub fn without_shapes(doc: &Document) -> Document {
    let mut heads = doc.clone();
    for at in 0..heads.pages.len() {
        if let Some(page) = heads.pages.get_mut(at) {
            Arc::make_mut(page).shapes = ShapeList::new();
        }
    }
    for at in 0..heads.masters.len() {
        if let Some(master) = heads.masters.get_mut(at) {
            Arc::make_mut(master).shapes = ShapeList::new();
        }
    }
    heads
}

/// What `doc` holds, whatever else holds some of it.
fn alone(doc: &Document) -> u64 {
    let mut w = Weigh::new(Way::Held, u64::MAX);
    w.document(doc, None);
    w.total
}

/// The documents of one page that hold `shapes` between them: one with all of them, or one for each run of so many. None for no shapes.
fn runs_of(shapes: &ShapeList, run: Option<usize>) -> Vec<Document> {
    if shapes.is_empty() {
        return Vec::new();
    }
    let Some(run) = run.filter(|run| (1..shapes.len()).contains(run)) else { return vec![one_page(shapes.clone())] };
    let mut rest = shapes.iter().cloned();
    let mut runs = Vec::with_capacity(shapes.len().div_ceil(run));
    loop {
        let next: ShapeList = rest.by_ref().take(run).collect();
        if next.is_empty() {
            return runs;
        }
        runs.push(one_page(next));
    }
}

/// A document of one page that holds `shapes`.
fn one_page(shapes: ShapeList) -> Document {
    let mut page = Page::new(0, "");
    page.shapes = shapes;
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page));
    doc
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/model/weigh/by_part/tests.rs"]
mod tests;

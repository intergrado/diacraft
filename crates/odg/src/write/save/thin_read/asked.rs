//! **What a save asks of each page of the file it goes into** ([`Asked`]), and the pages of its read completed with what the index holds of them.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::package::NamedLeads;
use diacraft_doc::{Document, Page, Shape};

use crate::index::{HeldPage, ITEM_BYTES, PageRead, PageShapes, ShapeIndex};
use crate::read::scope::Scope;
use crate::write::WriteError;
use crate::write::save::bare_shape;
use crate::{PageSource, ReadCost};

/// What a save says of an index whose pages have other shape elements than the file's.
pub(in crate::write) const WORDS_OTHER_ELEMENTS: &str = "the index is not the file's: it holds other shape elements than the file does";

/// What a save asks of each page of the file, by where the page is in it. None: the file is read whole.
pub(super) struct Asked<'a> {
    pages: HashMap<PageSource, OfPage<'a>>,
}

/// What a save asks of one page of the file.
enum OfPage<'a> {
    /// The save before made or changed the page, which it had so, and where its shapes stand is asked for or not.
    Saved { page: &'a Arc<Page>, places: bool },
    /// The page is as it was read.
    AsRead(PageAsRead<'a>),
}

/// A page of the file as it was read.
struct PageAsRead<'a> {
    entry: &'a PageShapes,
    page: &'a Page,
    /// The ordinals of the shapes at its top level that the drawing still shares.
    shared: HashSet<u32>,
}

impl<'a> Asked<'a> {
    /// What the save of `doc` asks of the file of `index`: nothing less than the whole of it where the index does not hold every page.
    pub(super) fn of(doc: &Document, index: &'a ShapeIndex) -> Asked<'a> {
        if !holds_every_page(index) || crate::test_support::whole_reads::asked() {
            return Asked { pages: HashMap::new() };
        }
        let drawn = pages_by_id(doc);
        let entries = (0..index.pages()).filter_map(|at| index.page(at));
        let pages = entries.filter_map(|entry| {
            let now = entry.page_id().and_then(|id| drawn.get(&id).copied());
            let asked = match entry.held_page()? {
                HeldPage::AsSaved(page) => OfPage::Saved { page, places: places_asked(page, now) },
                HeldPage::AsRead(page) => OfPage::AsRead(PageAsRead { entry, page, shared: shared_shapes(entry, page, now) }),
            };
            Some((entry.source, asked))
        });
        Asked { pages: pages.collect() }
    }

    /// Whether the file is read whole.
    pub(super) fn is_whole(&self) -> bool {
        self.pages.is_empty()
    }

    /// What the read makes of the shape with the ordinal `ordinal` at the top level of the page `source`.
    pub(super) fn scope(&self, source: PageSource, ordinal: u32) -> Scope {
        match self.pages.get(&source) {
            None => Scope::Keep,
            Some(OfPage::Saved { places, .. }) => Scope::Bare { places: *places },
            Some(OfPage::AsRead(page)) if page.shared.contains(&ordinal) => Scope::Skip,
            Some(OfPage::AsRead(_)) => Scope::Note,
        }
    }

    /// Puts into `doc` the shapes and the connections of each page that is as it was read, completes what `index` says of the shapes that were passed over, and gives what a read of the whole file
    /// costs, of which `cost` is what this one did.
    pub(super) fn complete(&self, doc: &mut Document, index: &mut ShapeIndex, mut cost: ReadCost, held: &ReadCost) -> Result<ReadCost, WriteError> {
        let noted = items_of_the_note(doc);
        cost.largest_shape_items = self.largest_beside_the_pages_as_read(index, cost.largest_shape_items);
        for (at, entry) in index.pages_mut().iter_mut().enumerate() {
            let Some(OfPage::AsRead(was)) = self.pages.get(&entry.source) else { continue };
            if !are_alike(entry, was.entry) {
                return Err(WriteError::Mismatch(WORDS_OTHER_ELEMENTS));
            }
            if let Some(page) = doc.pages.get_mut(at) {
                cost.items = cost.items.saturating_add(items_of_the_markers(page, was.page));
                let page = Arc::make_mut(page);
                page.shapes = was.page.shapes.clone();
                page.connects = was.page.connects.clone();
            }
            cost = with_page(cost, *entry.read(), *was.entry.read());
            let read = std::mem::replace(entry, PageShapes::new(was.entry.source));
            *entry = read.with_skipped_from(was.entry, &skipped(was));
            let mut left = was.entry.left_to_master().iter().map(|left| (left.id, left.shape.clone())).collect();
            entry.hold_left_to_master(&mut left);
        }
        let items = cost.items.saturating_add(self.items_of_the_whole_note(doc, index)).saturating_sub(noted);
        let most_items_given_back = cost.most_items_given_back.max(held.most_items_given_back);
        Ok(ReadCost { items, most_items_given_back, shape_figures: held.shape_figures, ..cost })
    }

    /// The most that one shape cost this read, `largest`, where that was a shape of none of the pages that are as they were read: what a read of the whole of such a page said takes the place of what this
    /// one did. A shape of it may cost this read more, which pays with it for what a shape that was passed over would have.
    fn largest_beside_the_pages_as_read(&self, index: &ShapeIndex, largest: u64) -> u64 {
        let entries = || (0..index.pages()).filter_map(|at| index.page(at));
        let is_as_read = |entry: &&PageShapes| matches!(self.pages.get(&entry.source), Some(OfPage::AsRead(_)));
        if entries().filter(is_as_read).any(|entry| entry.read().largest >= largest) {
            return entries().filter(|entry| !is_as_read(entry)).map(|entry| entry.read().largest).max().unwrap_or(0);
        }
        largest
    }

    /// The items that a read of the whole file is charged for its note of the names that shapes say, where `doc` has the shapes of the pages as they were read, and those of the other pages are told as
    /// the save before had them.
    fn items_of_the_whole_note(&self, doc: &Document, index: &ShapeIndex) -> u64 {
        let saved = (0..index.pages()).filter_map(|at| match self.pages.get(&index.page(at)?.source)? {
            OfPage::Saved { page, .. } => Some((at, Arc::clone(page))),
            OfPage::AsRead(_) => None,
        });
        let mut whole = None;
        for (at, page) in saved {
            if let Some(slot) = whole.get_or_insert_with(|| doc.clone()).pages.get_mut(at) {
                *slot = page;
            }
        }
        items_of_the_note(whole.as_ref().unwrap_or(doc))
    }

    /// The bytes that the shapes of `doc` on the pages that the save before made take, before the shapes of the others are put into it.
    pub(super) fn bare_bytes(&self, doc: &Document, index: &ShapeIndex) -> u64 {
        let pages = doc.pages.iter().enumerate().filter(|(at, _)| {
            let source = index.page(*at).map(|entry| entry.source);
            source.is_some_and(|source| matches!(self.pages.get(&source), Some(OfPage::Saved { .. })))
        });
        pages.map(|(_, page)| bare_shape::price(page.shapes.iter())).fold(0, u64::saturating_add)
    }
}

/// The pages of `doc` by their `ID`s.
pub(super) fn pages_by_id(doc: &Document) -> HashMap<u32, &Page> {
    doc.pages.iter().map(|page| (page.id, &**page)).collect()
}

/// Whether where the shapes stand is asked for of a page of the file that the save before made or changed: `saved` is the page as that save had it, and `now` the one of the drawing.
pub(super) fn places_asked(saved: &Page, now: Option<&Page>) -> bool {
    bare_shape::asks_for_places(saved) || now.is_some_and(bare_shape::asks_for_places)
}

/// The items that a read is charged for the note of what the shapes of `doc` name ([`NamedLeads`]).
fn items_of_the_note(doc: &Document) -> u64 {
    NamedLeads::most_bytes(doc).div_ceil(ITEM_BYTES)
}

/// Whether the index goes with a file and holds every page of it beside the drawing.
pub(super) fn holds_every_page(index: &ShapeIndex) -> bool {
    index.fingerprint().is_some() && (0..index.pages()).all(|at| index.page(at).is_some_and(|entry| entry.held_page().is_some()))
}

/// The ordinals of the shapes at the top level of `page` that `now`, the page of the drawing, still shares. None where a save has since changed something beside the shapes that a shape is read by, and
/// not one whose `ID` another shape at the top level has too: the index tells the two apart no more.
fn shared_shapes(entry: &PageShapes, page: &Page, now: Option<&Page>) -> HashSet<u32> {
    let Some(now) = now.filter(|_| !entry.read().beside_changed) else { return HashSet::new() };
    let drawn: HashSet<*const Shape> = now.shapes.iter().map(Arc::as_ptr).collect();
    let mut met: HashSet<u32> = HashSet::new();
    let twice: HashSet<u32> = page.shapes.iter().map(|shape| shape.id).filter(|id| !met.insert(*id)).collect();
    let shared = page.shapes.iter().filter(|shape| drawn.contains(&Arc::as_ptr(shape)) && !twice.contains(&shape.id));
    shared.filter_map(|shape| entry.ordinal(shape.id)).collect()
}

/// The `ID`s of the shapes that the read passed over on `was`, members of groups included.
fn skipped(was: &PageAsRead<'_>) -> HashSet<u32> {
    let is_shared = |shape: &&Arc<Shape>| was.entry.ordinal(shape.id).is_some_and(|ordinal| was.shared.contains(&ordinal));
    let mut stack: Vec<&Shape> = was.page.shapes.iter().filter(is_shared).map(|shape| &**shape).collect();
    let mut out = HashSet::new();
    while let Some(shape) = stack.pop() {
        out.insert(shape.id);
        stack.extend(shape.children.iter().map(|member| &**member));
    }
    out
}

/// The items that a read of the whole page is charged beside those of `read`, which passed over its shapes, for the walk of them that puts the deleted-member markers of DiaCraft's document file back
/// among them. Those are all that `read` has where the file holds any.
fn items_of_the_markers(read: &Page, whole: &Page) -> u64 {
    if read.shapes.iter().any(|shape| shape.del) { whole.shapes.len().saturating_sub(read.shapes.len()) as u64 } else { 0 }
}

/// Whether two entries of one page number the same elements alike.
fn are_alike(one: &PageShapes, other: &PageShapes) -> bool {
    one.elements() == other.elements() && one.kept() == other.kept() && one.faces() == other.faces() && one.ordinal_map() == other.ordinal_map()
}

/// `cost` with what a read of the whole of a page cost, `whole`, in place of what this read of it did, `read`.
fn with_page(cost: ReadCost, read: PageRead, whole: PageRead) -> ReadCost {
    ReadCost {
        items: cost.items.saturating_add(whole.items).saturating_sub(read.items),
        shape_items: cost.shape_items.saturating_add(whole.let_go).saturating_sub(read.let_go),
        largest_shape_items: cost.largest_shape_items.max(whole.largest),
        tree_nodes: cost.tree_nodes.max(whole.tree_nodes),
        media_bytes: cost.media_bytes.saturating_add(whole.media_bytes).saturating_sub(read.media_bytes),
        ..cost
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/save/thin_read/asked/tests.rs"]
mod tests;

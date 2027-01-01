//! Which element of the file each shape came from: a save maps shapes back to the elements of their page
//! through the [`ShapeIndex`], and splices an edit into the element and nothing else.
//!
//! The reader numbers each page's drawing shapes in pre-order, and a shape takes its ordinal as its `ID` unless its own automatic style carries a
//! DiaCraft id that no earlier shape on the page carries. Every drawing shape element is numbered, those kept without being modelled included,
//! so that the numbers of the others do not move when a later reader models more. A new shape takes an `ID` above the page's high-water mark
//! ([`ShapeIndex::next_id`]).
mod file_route;
mod fingerprint;
mod held_page;
mod page_read;
mod page_shapes;
mod read_cost;

pub use held_page::HeldPage;
pub use page_shapes::PageShapes;
pub use read_cost::ReadCost;
pub use read_cost::{ITEM_BYTES, TREE_NODE_BYTES};

pub(crate) use read_cost::TREE_ALONE_BYTES;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Page};

use crate::Unrouted;
use crate::ext::connects::{KeptGlue, KeptRow};
use crate::figures::Weight;
pub(crate) use file_route::FileRoute;
pub(crate) use fingerprint::Fingerprint;
pub(crate) use page_read::PageRead;
pub(crate) use page_shapes::{GivenAlt, MasterLink};

use crate::write::elements::groups::GroupGlue;

/// Where a background page that the file lacks comes from: a save gives it a master page, and a place with it.
pub(crate) const NEW_MASTER: PageSource = PageSource::MasterPage(usize::MAX);

/// The element a page of the document came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PageSource {
    /// The `draw:page` with this ordinal among the drawing's pages, from 0.
    Page(usize),
    /// The `style:master-page` with this ordinal among the master pages, from 0: a master page holding shapes, read as a background page.
    MasterPage(usize),
}

/// Where each page's shapes came from: for each page of the document, in the order of `Document::pages`, where it came from ([`PageSource`]), the
/// ordinal of each shape's element by `ID`, the ordinals of the elements that are no shape of the drawing, and the high-water mark, which counts every number
/// and every DiaCraft id the page holds. An element that is no shape of the drawing (a marker of an earlier build) has none in the model, so a writer keeps its bytes; it is not a deleted
/// shape.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShapeIndex {
    pages: Vec<PageShapes>,
    cost: ReadCost,
    /// The parts of the file that this index goes with: the one that was read, or the one the last save made. None for an index made with no file.
    fingerprint: Option<Fingerprint>,
    /// The connections that DiaCraft's data in the file keeps, as the last save had them: those of the pages the save made or changed go with [`PageShapes::saved`].
    kept_glue: Arc<KeptGlue>,
    /// The file that this index goes with names the body of its drawing `office:graphics` (`package/old_body.rs`): a save mends a copy of the file before it looks at it.
    old_body: bool,
}

/// A package as it was read, for a save that splices an edit into it.
#[derive(Clone, Copy, Debug)]
pub struct OriginalPackage<'a> {
    /// The file's bytes, as read.
    pub bytes: &'a [u8],
    /// The index the read gave, or the one the last save gave.
    pub index: &'a ShapeIndex,
}

impl ShapeIndex {
    pub(crate) fn push(&mut self, page: PageShapes) {
        self.pages.push(page);
    }

    /// An index of these pages, in the order of the document's, with the cost of the read it stands for.
    pub(crate) fn from_pages(pages: Vec<PageShapes>, cost: ReadCost) -> ShapeIndex {
        ShapeIndex { pages, cost, fingerprint: None, kept_glue: Arc::default(), old_body: false }
    }

    /// The parts of the file that the read or the save that made this index had, when one did.
    pub(crate) fn fingerprint(&self) -> Option<&Fingerprint> {
        self.fingerprint.as_ref()
    }

    /// Notes the parts of the file this index goes with.
    pub(crate) fn with_fingerprint(mut self, fingerprint: Fingerprint) -> ShapeIndex {
        self.fingerprint = Some(fingerprint);
        self
    }

    /// Whether the file that this index goes with names the body of its drawing `office:graphics`.
    pub(crate) fn has_old_body(&self) -> bool {
        self.old_body
    }

    pub(crate) fn set_old_body(&mut self, old: bool) {
        self.old_body = old;
    }

    /// This index, for a file whose data keeps the connections `glue`.
    pub(crate) fn with_kept_glue(mut self, glue: Arc<KeptGlue>) -> ShapeIndex {
        self.kept_glue = glue;
        self
    }

    /// The connections that the file's data keeps of the page at `page`, as the save that made or changed the page had them; `None` for a page that is as it was read.
    pub(crate) fn saved_glue(&self, page: usize) -> Option<&[KeptRow]> {
        let page = self.page(page)?;
        page.saved()?;
        Some(self.kept_glue.of(page.page_id()?))
    }

    /// What the read that made the model cost: see [`ReadCost`]. All zeros for an index no read made.
    pub fn read_cost(&self) -> &ReadCost {
        &self.cost
    }

    /// Sets what the read cost.
    pub(crate) fn set_read_cost(&mut self, cost: ReadCost) {
        self.cost = cost;
    }

    /// Records the figures of the model the read made.
    pub(crate) fn set_figures(&mut self, figures: crate::figures::Figures) {
        self.cost.figures = figures;
    }

    /// Takes out the shapes of the page at `page` whose title or description may be their master's ([`PageShapes::note_given_alt`]).
    pub(crate) fn take_given_alt(&mut self, page: usize) -> Vec<GivenAlt> {
        self.pages.get_mut(page).map(PageShapes::take_given_alt).unwrap_or_default()
    }

    /// Takes out the connectors of the pages whose element holds no path, in the order of the pages.
    pub(crate) fn take_unrouted(&mut self) -> Vec<Unrouted> {
        let of_page = |(page, entry): (usize, &mut PageShapes)| {
            entry.take_unrouted().into_iter().map(move |(id, skew)| Unrouted { page, id, skew }).collect::<Vec<_>>()
        };
        self.pages.iter_mut().enumerate().flat_map(of_page).collect()
    }

    /// The groups of the file whose `draw:glue-point` elements are their own connection points, by the `ID` of the page and of the group.
    pub(crate) fn groups_with_own_glue(&self) -> HashSet<(u32, u32)> {
        let of_page =
            |page: &PageShapes| page.group_glue().iter().filter(|(_, glue)| **glue == GroupGlue::Own).map(|(group, _)| *group).collect::<Vec<u32>>();
        self.pages
            .iter()
            .filter_map(|page| Some((page.page_id()?, of_page(page))))
            .flat_map(|(id, groups)| groups.into_iter().map(move |group| (id, group)))
            .collect()
    }

    /// The shapes of the page at `page` in `Document::pages`.
    pub fn page(&self, page: usize) -> Option<&PageShapes> {
        self.pages.get(page)
    }

    /// The entries of the pages, in the order of the document's.
    pub(crate) fn entries(&self) -> &[PageShapes] {
        &self.pages
    }

    /// Weighs the entries of the pages, each as [`PageShapes::weigh`] does, and the connections that are kept beside them.
    pub(crate) fn weigh(&self, weight: &mut Weight) {
        weight.places(&self.pages);
        self.pages.iter().for_each(|entry| entry.weigh(weight));
        weight.held_once(&self.kept_glue, |weight, glue| glue.weigh(weight));
    }

    /// The entries of the pages, to change them.
    pub(crate) fn pages_mut(&mut self) -> &mut [PageShapes] {
        &mut self.pages
    }

    /// The index with its entries in the order of the pages of a model whose `ID`s are `ids`: the entry of each page, found by the `ID` the index recorded for it, and an
    /// entry that holds no shape for a page the index lacks (a page the model added, whose every shape is new). A caller that goes through the index by the place of the
    /// model's pages (the engine's flattening of the shapes a save writes) reads the entry of the page it is looking at after the pages were added, taken away or put
    /// in another order. `None` when the entries already stand as the `ID`s say, and when the index does not say which page each entry is (an entry made without an
    /// `ID`): the index is then read by place, as it always was.
    pub fn aligned_to(&self, ids: &[u32]) -> Option<ShapeIndex> {
        let same = ids.len() == self.pages.len() && self.pages.iter().zip(ids).all(|(entry, id)| entry.page_id() == Some(*id));
        if same || self.pages.iter().any(|entry| entry.page_id().is_none()) {
            return None;
        }
        let mut places: HashMap<u32, usize> = HashMap::with_capacity(self.pages.len());
        for (at, entry) in self.pages.iter().enumerate() {
            if let Some(id) = entry.page_id() {
                places.entry(id).or_insert(at);
            }
        }
        let pages = ids
            .iter()
            .map(|id| match places.get(id).and_then(|at| self.pages.get(*at)) {
                Some(entry) => entry.clone(),
                None => PageShapes::new(PageSource::Page(usize::MAX)).with_page_id(*id),
            })
            .collect();
        Some(ShapeIndex { pages, cost: self.cost, fingerprint: None, kept_glue: Arc::clone(&self.kept_glue), old_body: self.old_body })
    }

    /// Whether the file holds the page at `at`, which the drawing has as a background page or not (`background`), as a page of the other kind: a save takes its element out and makes one of the
    /// other kind, with every shape of it.
    pub fn is_of_another_kind(&self, at: usize, background: bool) -> bool {
        self.page(at).is_some_and(|entry| !entry.ordinal_map().is_empty() && background != matches!(entry.source, PageSource::MasterPage(_)))
    }

    /// Gives the entry at `at` the `ID` of the page of the model it stands for.
    pub(crate) fn set_page_id(&mut self, at: usize, id: u32) {
        if let Some(page) = self.pages.get_mut(at) {
            page.page_id = Some(id);
        }
    }

    /// **Holds the pages of `doc` as the pages the save was given**, in place of the ones the entries were made with: the model writer splices a copy of its caller's
    /// drawing with what DiaCraft's document file carries taken out of its pages (a VSDX page's relationship, part name, attributes and elements), and its caller saves **its own** drawing next, which
    /// a read of the file gives back whole. Held as the copy, every page of a VSDX drawing saved as an `.odg` was "not that page" to the next save, which wrote it again as a new page, with no edit made.
    /// Each entry that holds a page as saved takes the page of `doc` at its place when that page has the entry's `ID`; any other entry is left as it is. One look at each entry, and no copy.
    pub(crate) fn hold_pages_of(&mut self, doc: &Document) {
        for (entry, page) in self.pages.iter_mut().zip(doc.pages.iter()) {
            if entry.saved().is_some() && entry.page_id == Some(page.id) {
                entry.held_page = Some(HeldPage::AsSaved(Arc::clone(page)));
            }
        }
    }

    /// Notes the shapes `groups`, each by the `ID` of its page and its own, as groups without their members whose element is the plain shape they draw ([`PageShapes::was_a_group`]): the element does not
    /// say it, so whoever wrote the file does. A group the file holds as a `draw:g`, or not at all, is left as it is. One look at each group and each page.
    pub fn note_once_groups(&mut self, groups: impl IntoIterator<Item = (u32, u32)>) {
        let mut of_page: HashMap<u32, Vec<u32>> = HashMap::new();
        for (page, group) in groups {
            of_page.entry(page).or_default().push(group);
        }
        if of_page.is_empty() {
            return;
        }
        for page in &mut self.pages {
            for group in page.page_id.and_then(|id| of_page.get(&id)).into_iter().flatten() {
                page.note_once_group(*group);
            }
        }
    }

    /// **Holds the pages of `doc` as the reader gives them**, each with the entry at its place: `doc` is the drawing that this index is made with, and nothing has changed it since it was read. The
    /// pages are the drawing's own, and none is copied.
    pub(crate) fn hold_as_read(&mut self, doc: &Document) {
        for (entry, page) in self.pages.iter_mut().zip(doc.pages.iter()) {
            entry.held_page = Some(HeldPage::AsRead(Arc::clone(page)));
        }
    }

    /// Lets `complete` work out the values of `doc` that a read has not the means for (a width that needs fonts), **as a part of the read and not as an edit**: `doc` is the drawing that this index is
    /// made with, and nothing else has changed it since it was read. The pages held as read are the drawing's own while it runs and after it, so that none is copied.
    pub fn complete_the_read(&mut self, doc: &mut Document, complete: impl FnOnce(&mut Document)) {
        let held = self.pages.iter().any(|entry| matches!(entry.held_page(), Some(HeldPage::AsRead(_))));
        self.let_go_of_pages_as_read();
        complete(doc);
        if held {
            self.hold_as_read(doc);
        }
    }

    /// **Holds the pages of `doc` as the file reads, routed**: `doc` is the drawing that this index was made with, whose connectors with no path in the file ([`crate::ReadReport::unrouted`]) the caller has
    /// given their routes. A save compares its drawing with these pages, so a route that comes of the file alone is no edit. Only a page that is held as it was read takes the page of `doc` at its place.
    pub fn hold_routed(&mut self, doc: &Document) {
        for (entry, page) in self.pages.iter_mut().zip(doc.pages.iter()) {
            if entry.page_id == Some(page.id) && matches!(entry.held_page, Some(HeldPage::AsRead(_))) {
                entry.held_page = Some(HeldPage::AsRead(Arc::clone(page)));
            }
        }
    }

    /// Lets go of the pages held as read, where the index goes on with other bytes than those that were read.
    pub(crate) fn let_go_of_pages_as_read(&mut self) {
        for entry in &mut self.pages {
            if entry.saved().is_none() {
                entry.held_page = None;
            }
        }
    }

    /// The pages that the index holds beside the drawing ([`PageShapes::held_page`]), in the order of its entries: memory that a caller counts where its drawing no longer shares it.
    pub fn held_pages(&self) -> impl Iterator<Item = &Arc<Page>> {
        self.pages.iter().filter_map(|entry| entry.held_page().map(HeldPage::page))
    }

    /// **Holds other shapes than the ones the save was given**: `next` says, for the `ID` of a page and a shape of its top level, the shape that the caller saves next in its place. The caller gave the
    /// writer copies that hold more ([`WriteOptions::style_looks`](crate::write::WriteOptions::style_looks)). Everything else of a page is left as the writer holds it.
    pub fn hold_shapes(&mut self, next: impl Fn(u32, &Arc<diacraft_doc::Shape>) -> Option<Arc<diacraft_doc::Shape>>) {
        for entry in &mut self.pages {
            let (Some(id), Some(HeldPage::AsSaved(page))) = (entry.page_id, entry.held_page.as_mut()) else { continue };
            let others: Vec<_> = page.shapes.iter().enumerate().filter_map(|(at, shape)| Some((at, next(id, shape)?))).collect();
            if others.is_empty() {
                continue;
            }
            let shapes = &mut Arc::make_mut(page).shapes;
            for (at, shape) in others {
                // (The place is one of the list's own, so it is set.)
                let _ = shapes.set(at, shape);
            }
        }
    }

    /// How many pages the index holds: as many as the document.
    pub fn pages(&self) -> usize {
        self.pages.len()
    }

    /// The ordinal of the element of shape `id` on the page at `page`, from 1 in the page's document order.
    pub fn ordinal(&self, page: usize, id: u32) -> Option<u32> {
        self.page(page)?.ordinal(id)
    }

    /// The page's high-water mark: no shape on it has a larger `ID`.
    pub fn high_water(&self, page: usize) -> Option<u32> {
        self.page(page).map(PageShapes::high_water)
    }

    /// The `ID` a new shape on the page takes: one above the high-water mark, or `None` past `u32::MAX` or for a page the index does not
    /// hold.
    pub fn next_id(&self, page: usize) -> Option<u32> {
        self.high_water(page)?.checked_add(1)
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/index/tests.rs"]
mod tests;

//! Auto Size the other way: a page that lets go of the whole sheets at its edges that hold nothing (`docs/commands/page.md`).
//!
//! [`shrink_pages`] runs once in the step of an edit, after its last route and after the growth, and once at the end of an undo group. A page of whole sheets is looked at only when the edit took
//! something from a sheet at one of its edges ([`Look::lost`]) or turned Auto Size on. A page of another size is made whole sheets by the first edit that puts, moves, sizes or takes away
//! something that holds one ([`Look::edited`]) or by turning Auto Size on. What each chunk of its shapes holds is kept in the session's index of the page
//! (`page_index/boxes.rs`), so that a look reads the chunks the edit replaced and no other. The sheets that go at the left and the bottom carry the drawing back, as carries it the other way.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CHUNK, Cell, Document, Owner, Page, Shape, ShapeList, ShapeRef, ShapeType, SheetRef};

use crate::draw::auto_size::auto_size_on;
use crate::draw::decor::{is_design_page, users};
use crate::draw::page_index;
use crate::draw::page_setup::{Geometry, geometry};
use crate::draw::page_sized::follows_its_page;
use crate::draw::read::Reader;
use crate::draw::route::P;

use super::{EDGE, Grown, MAX_SHIFT_SHAPES, SheetWay, Span, Work, extent, resize, sheet_ways};

/// A page with Auto Size on, as an edit left it.
struct Look {
    page: u32,
    g: Geometry,
    /// Its sheets across, and down.
    ways: (SheetWay, SheetWay),
    /// Whether its drawing may be carried.
    carries: bool,
    /// Whether its width, and its height, may be written: not one protected by `GUARD`.
    free: (bool, bool),
}

/// What a page becomes: its size, and how far its drawing is carried.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Trimmed {
    size: P,
    carry: P,
}

impl Look {
    /// Page `page` of `doc`, or `None` when Auto Size does not size it: it is off, or the page follows the size of the pages that show it.
    fn of(doc: &Document, page: u32) -> Option<Look> {
        auto_size_on(&Reader::new(doc), &SheetRef::Page(page)).then(|| Look::at(doc, page)).flatten()
    }

    /// Page `page` of `doc`, whatever Auto Size says, or `None` when it follows the size of the pages that show it.
    fn at(doc: &Document, page: u32) -> Option<Look> {
        let held = doc.page(page)?;
        let reader = Reader::new(doc);
        if is_design_page(doc, held) && users(doc).contains_key(&page) {
            return None;
        }
        let g = geometry(doc, &reader, page).ok()?;
        let ways = sheet_ways(&reader, page, &g)?;
        let is_free = |name: &str| !held.sheet.cell(name).is_some_and(Cell::is_guarded);
        Some(Look { page, g, ways, carries: held.shapes.len() <= MAX_SHIFT_SHAPES, free: (is_free("PageWidth"), is_free("PageHeight")) })
    }

    /// Whether the page is a count of whole sheets each way.
    fn is_whole(&self) -> bool {
        self.ways.0.is_whole(self.g.width) && self.ways.1.is_whole(self.g.height)
    }

    /// Whether the edit that made `doc` of `before` put, moved, sized, turned or took away something that holds a sheet: a shape or a connector that it changed no longer stands where it did. What was
    /// before is carried as far as Auto Size carried it (`grown`).
    fn edited(&self, doc: &Document, before: &Document, grown: &Grown) -> bool {
        let (Some(now), Some(was)) = (doc.page(self.page), before.page(self.page)) else { return false };
        let (now_reader, was_reader) = (Reader::new(doc), Reader::new(before));
        let carry = grown.on(self.page).carry;
        let carry = (carry.0 * self.g.k, carry.1 * self.g.k);
        let left: HashMap<u32, (usize, &Arc<Shape>)> = page_index::unshared(&now.shapes, Some(&was.shapes))
            .into_iter()
            .filter(|(_, shape)| holds(shape))
            .map(|(at, shape)| (shape.id, (at, shape)))
            .collect();
        let had: HashSet<u32> = was.shapes.iter().filter(|shape| holds(shape)).map(|shape| shape.id).collect();
        let (mut was_work, mut now_work) = (Work::new(), Work::new());
        left.keys().any(|id| !had.contains(id))
            || page_index::unshared(&was.shapes, Some(&now.shapes)).into_iter().filter(|(_, shape)| holds(shape)).any(|(at, shape)| {
                left.get(&shape.id).is_none_or(|(place, same)| {
                    !Arc::ptr_eq(same, shape)
                        && !self.span(&was_reader, at, &mut was_work).carried(carry).is_near(self.span(&now_reader, *place, &mut now_work))
                })
            })
    }

    /// What the page becomes when it is made the whole sheets that hold all that holds one.
    fn fitted_to_shapes(&self, doc: &Document) -> Option<Trimmed> {
        let list = &doc.page(self.page)?.shapes;
        let (reader, mut work) = (Reader::new(doc), Work::new());
        let held = list
            .iter()
            .enumerate()
            .filter(|(_, shape)| holds(shape))
            .fold(Span::default(), |held, (place, _)| held.joined(self.span(&reader, place, &mut work)));
        let across = if self.free.0 { self.ways.0.fitted(held.across(), self.carries) } else { (self.g.width, 0.0) };
        let up = if self.free.1 { self.ways.1.fitted(held.up(), self.carries) } else { (self.g.height, 0.0) };
        Some(Trimmed { size: (across.0, up.0), carry: (across.1, up.1) })
    }

    fn size(&self) -> P {
        (self.g.width, self.g.height)
    }

    /// What the page becomes when `held` is all that stands on it, or `None` when it keeps its sheets.
    fn trimmed(&self, held: Span) -> Option<Trimmed> {
        let across = self.ways.0.trimmed(self.g.width, held.across(), self.carries).filter(|_| self.free.0);
        let up = self.ways.1.trimmed(self.g.height, held.up(), self.carries).filter(|_| self.free.1);
        if across.is_none() && up.is_none() {
            return None;
        }
        let (across, up) = (across.unwrap_or((self.g.width, 0.0)), up.unwrap_or((self.g.height, 0.0)));
        Some(Trimmed { size: (across.0, up.0), carry: (across.1, up.1) })
    }

    /// How much of the page `held` takes, in sheets, counted from the left, the right, the bottom and the top.
    fn taken(&self, held: Span) -> [f64; 4] {
        let (across, up) = (self.ways.0.taken(held.across(), self.g.width), self.ways.1.taken(held.up(), self.g.height));
        [across.0, across.1, up.0, up.1]
    }

    /// The box of the shape at `place` of the list of the page, off the page too.
    fn span(&self, reader: &Reader<'_>, place: usize, work: &mut Work) -> Span {
        let Ok(place) = u32::try_from(place) else { return Span::default() };
        let at = ShapeRef { owner: Owner::Page(self.page), path: vec![place] };
        Span::round(&extent(reader, reader.doc(), &at, self.g.k, work))
    }

    /// Whether the edit that made `doc` of `before` took something from a sheet: whether a shape or a connector that it changed takes fewer sheets, counted from some side of the page, than where it
    /// was. The two are compared on the page as it is now, so what was before is carried as far as Auto Size carried it (`grown`). A page whose size or scale the edit set is not asked: its shapes
    /// did not leave a sheet, the sheets did.
    fn lost(&self, doc: &Document, before: &Document, grown: &Grown) -> bool {
        let (Some(now), Some(was)) = (doc.page(self.page), before.page(self.page)) else { return false };
        let (now_reader, was_reader) = (Reader::new(doc), Reader::new(before));
        let Ok(old) = geometry(before, &was_reader, self.page) else { return false };
        let (added, k) = (grown.on(self.page), self.g.k);
        let as_it_was = |old: f64, added: f64, now: f64| (old + added * k - now).abs() <= EDGE;
        if (old.k - k).abs() > EDGE || !as_it_was(old.width, added.size.0, self.g.width) || !as_it_was(old.height, added.size.1, self.g.height) {
            return false;
        }
        let carry = (added.carry.0 * k, added.carry.1 * k);
        let left: HashMap<u32, (usize, &Arc<Shape>)> = page_index::unshared(&now.shapes, Some(&was.shapes))
            .into_iter()
            .filter(|(_, shape)| holds(shape))
            .map(|(at, shape)| (shape.id, (at, shape)))
            .collect();
        let one_sheet = self.taken(Span::default());
        let (mut was_work, mut now_work) = (Work::new(), Work::new());
        page_index::unshared(&was.shapes, Some(&now.shapes)).into_iter().filter(|(_, shape)| holds(shape)).any(|(at, shape)| {
            let found = left.get(&shape.id);
            if found.is_some_and(|(_, same)| Arc::ptr_eq(same, shape)) {
                return false;
            }
            let taken = self.taken(self.span(&was_reader, at, &mut was_work).carried(carry).on_page(self.size()));
            if taken == one_sheet {
                return false;
            }
            let span = found.map_or_else(Span::default, |(at, _)| self.span(&now_reader, *at, &mut now_work).on_page(self.size()));
            taken.iter().zip(self.taken(span)).any(|(was, now)| *was > now)
        })
    }

    /// What the page becomes for the shapes it holds, or `None` when something stands on the sheets at its edges. The chunks whose boxes are kept are asked first, and the others are read only for as
    /// long as an edge is free.
    fn trimmed_to_shapes(&self, doc: &Document) -> Option<Trimmed> {
        let list = &doc.page(self.page)?.shapes;
        let kept = page_index::ask(|index| index.boxes(doc, list, self.g.k));
        let mut held = Span::default();
        let mut unread = Vec::new();
        for (chunk, span) in kept.into_iter().enumerate() {
            match span {
                Some(span) if span.is_within(self.size()) => held = held.joined(span),
                _ => unread.push(chunk),
            }
        }
        let (reader, mut work, mut read) = (Reader::new(doc), Work::new(), Vec::new());
        let mut trimmed = self.trimmed(held);
        for chunk in unread {
            if trimmed.is_none() {
                break;
            }
            let (whole, on_page, keeps) = self.read_chunk(&reader, list, chunk, &mut work);
            if keeps {
                read.push((chunk, whole));
            }
            held = held.joined(on_page);
            trimmed = self.trimmed(held);
        }
        page_index::ask(|index| index.keep_boxes(doc, list, self.g.k, &read));
        trimmed
    }

    /// Reads the `chunk`-th chunk of `list`: the box round its shapes, the box round what of each is on the page, and whether the first may be kept, which hangs on the cells of the chunk and what
    /// they are inherited from alone.
    fn read_chunk(&self, reader: &Reader<'_>, list: &ShapeList, chunk: usize, work: &mut Work) -> (Span, Span, bool) {
        let first = chunk.saturating_mul(CHUNK);
        let asked = reader.worked().consulted();
        work.cut = false;
        let (mut whole, mut on_page) = (Span::default(), Span::default());
        for place in first..first.saturating_add(CHUNK) {
            let Some(shape) = list.get(place) else { break };
            crate::tally::draw::shape_read(1);
            if holds(shape) {
                let span = self.span(reader, place, work);
                whole = whole.joined(span);
                on_page = on_page.joined(span.on_page(self.size()));
            }
        }
        (whole, on_page, !work.cut && reader.worked().consulted() == asked)
    }

    /// Makes the page `trimmed`. → whether it lost a sheet. Where its drawing cannot be carried, as for a pin under `GUARD`, only the sheets at the right and the top come or go, and the page
    /// has one sheet at least: a drawing that stands whole to the left of the page or below it leaves none.
    fn make(&self, doc: &mut Document, trimmed: Trimmed) -> bool {
        let uncarried =
            |way: &SheetWay, size: f64, carry: f64| if carry > 0.0 { (size - carry).max(way.fitted(None, false).0) } else { size - carry };
        let size = (uncarried(&self.ways.0, trimmed.size.0, trimmed.carry.0), uncarried(&self.ways.1, trimmed.size.1, trimmed.carry.1));
        let far = Trimmed { size, carry: (0.0, 0.0) };
        [trimmed, far].into_iter().any(|to| self.write(doc, to))
    }

    fn write(&self, doc: &mut Document, to: Trimmed) -> bool {
        let sizes = [("PageWidth", self.g.width, to.size.0), ("PageHeight", self.g.height, to.size.1)];
        let writes: Vec<(&str, f64)> = sizes.into_iter().filter(|(_, was, now)| (was - now).abs() > EDGE).map(|(name, _, now)| (name, now)).collect();
        if writes.is_empty() {
            return false;
        }
        let backup = doc.clone();
        let made = resize(doc, self.page, &self.g, writes, to.carry).unwrap_or(false);
        if !made {
            *doc = backup;
        }
        made
    }
}

/// Makes the page the whole sheets that hold all that holds one, as its first edit would. → whether its size changed.
pub(in crate::draw) fn make_whole(doc: &mut Document, page: u32) -> bool {
    let Some(look) = Look::at(doc, page).filter(|look| !look.is_whole()) else { return false };
    look.fitted_to_shapes(doc).is_some_and(|fitted| look.make(doc, fitted))
}

/// Takes away the whole sheets at each side that hold nothing, of every page with Auto Size on that the edit which made `doc` of `before` took something from, or turned Auto Size on for.
/// `grown` is what Auto Size did to the pages since `before`. → whether a page lost a sheet.
///
/// A page that cannot be made smaller is left as it is, and the command goes on, as with a growth that cannot be made ([`super::fit_page`]).
pub(crate) fn shrink_pages(doc: &mut Document, before: &Document, grown: &Grown) -> bool {
    if !grown.may_shrink {
        return false;
    }
    let mut shrank = false;
    for page in changed_pages(doc, before) {
        let Some(look) = Look::of(doc, page) else { continue };
        let turned_on = !auto_size_on(&Reader::new(before), &SheetRef::Page(page));
        // A page of another size has no whole sheet at an edge to lose: the first edit or turning Auto Size on makes it whole.
        let found = if !look.is_whole() {
            (turned_on || look.edited(doc, before, grown)).then(|| look.fitted_to_shapes(doc)).flatten()
        } else if look.trimmed(Span::default()).is_some() && (turned_on || look.lost(doc, before, grown)) {
            look.trimmed_to_shapes(doc)
        } else {
            None
        };
        if let Some(trimmed) = found {
            shrank |= look.make(doc, trimmed);
        }
    }
    shrank
}

/// The pages of `before` that `doc` holds changed.
fn changed_pages(doc: &Document, before: &Document) -> Vec<u32> {
    let same = |a: &Arc<Page>, b: &Arc<Page>| Arc::ptr_eq(a, b);
    let changed = doc.pages.iter().enumerate().filter(|(at, page)| !before.pages.get(*at).is_some_and(|was| same(was, page)));
    changed
        .filter(|(_, page)| before.pages.iter().find(|was| was.id == page.id).is_some_and(|was| !same(was, page)))
        .map(|(_, page)| page.id)
        .collect()
}

/// Whether a shape of a page holds the sheets it stands on: not a deleted one, not a guide, and not a frame that takes the size of its page, which is on every sheet because the page is.
fn holds(shape: &Shape) -> bool {
    !(shape.del || shape.kind == ShapeType::Guide || follows_its_page(shape))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/page_fit/shrink/tests.rs"]
mod tests;

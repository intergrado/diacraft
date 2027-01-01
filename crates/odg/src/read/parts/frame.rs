//! A drawing without the shapes of its pages, with the rolls that say which there are.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, ShapeList};

use super::roll::PageRoll;
use crate::figures::Weight;
use crate::index::{PageSource, ShapeIndex};

/// What a read held at its end, in items.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Held {
    /// The drawing, the outlines of its shapes and what is kept for the shapes to come.
    pub(super) items: u64,
    /// What of that stays once the read is done: the frame and the report, by what they weigh ([`held_by_a_frame`](crate::figures::held_by_a_frame)).
    pub(super) stays: u64,
    /// The trees it parsed last.
    pub(super) trees: u64,
}

/// A drawing without the shapes of its pages, with the rolls that say which there are ([`super::read_frame`]).
#[derive(Clone, Debug)]
pub struct ReadFrame {
    /// The drawing: every page with its sheet, its connections and the markup it keeps, and no shape on one.
    pub doc: Document,
    rolls: Vec<PageRoll>,
    /// The place in the drawing of the page read from each source.
    places: HashMap<PageSource, usize>,
    /// The place of each master in the drawing, by its `ID`.
    masters: HashMap<u32, usize>,
    /// The `ID` of the style sheet at each place, when one is not its place: the markup names a style sheet by its place.
    style_ids: Option<Vec<u32>>,
    held: Held,
}

impl ReadFrame {
    /// The frame of `doc`, whose pages hold the outlines of their shapes. `orders` says of each page read the number of each shape among those met, in the order of the page.
    /// `held` is what the read held at its end.
    pub(super) fn of(mut doc: Document, index: &ShapeIndex, orders: Vec<(PageSource, Vec<usize>)>, held: Held) -> ReadFrame {
        let orders: HashMap<PageSource, Vec<usize>> = orders.into_iter().collect();
        let commented: HashSet<u32> = doc.comments.iter().filter(|comment| comment.shape.is_some()).map(|comment| comment.page).collect();
        let mut rolls = Vec::with_capacity(doc.pages.len());
        let mut places = HashMap::with_capacity(doc.pages.len());
        for at in 0..doc.pages.len() {
            let Some(page) = doc.pages.get_mut(at) else { continue };
            let source = index.page(at).map(|entry| entry.source);
            let order = source.and_then(|source| orders.get(&source)).map_or(&[][..], Vec::as_slice);
            rolls.push(PageRoll::of(&page.shapes, order, commented.contains(&page.id)));
            places.extend(source.map(|source| (source, at)));
            if !page.shapes.is_empty() {
                Arc::make_mut(page).shapes = ShapeList::new();
            }
        }
        let ids: Vec<u32> = doc.styles.iter().map(|style| style.id).collect();
        let moved = ids.iter().enumerate().any(|(at, id)| usize::try_from(*id).ok() != Some(at));
        ReadFrame {
            masters: doc.masters.iter().enumerate().map(|(at, master)| (master.id, at)).collect(),
            style_ids: moved.then_some(ids),
            rolls,
            places,
            held,
            doc,
        }
    }

    /// The roll of each page, in the order of the drawing's pages.
    pub fn rolls(&self) -> &[PageRoll] {
        &self.rolls
    }

    pub(super) fn held(&self) -> Held {
        self.held
    }

    /// Takes `items` for what stays of what the read held: no more than it held.
    pub(super) fn stays(&mut self, items: u64) {
        self.held.stays = items.min(self.held.items);
    }

    /// What the frame holds beside its drawing and the markers of its rolls.
    pub(crate) fn weigh(&self, weight: &mut Weight) {
        weight.places(&self.rolls);
        self.rolls.iter().for_each(|roll| roll.weigh(weight));
        weight.map(&self.places);
        weight.map(&self.masters);
        self.style_ids.iter().for_each(|ids| weight.places(ids));
    }

    /// The place in the drawing and the roll of the page read from `source`; `None` for a master page that is no page of the drawing.
    pub(super) fn page_of(&self, source: PageSource) -> Option<(usize, &PageRoll)> {
        let at = *self.places.get(&source)?;
        Some((at, self.rolls.get(at)?))
    }

    pub(super) fn masters(&self) -> &HashMap<u32, usize> {
        &self.masters
    }

    pub(super) fn style_ids(&self) -> Option<&[u32]> {
        self.style_ids.as_deref()
    }
}

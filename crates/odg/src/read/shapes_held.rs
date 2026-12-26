//! What a read holds of the shapes of the pages: whether it keeps them, how many it holds at once, and what of its charges is let go of with them.
//!
//! A read that makes a model keeps every shape, but those it was asked to note ([`scope`](super::scope)). The read of a file's package data ([`package_data`](super::package_data)) keeps none: what an element of a page or of a master page made is let go of
//! before the next element is read. In both, the items each such element cost are measured, less what the read holds for the elements after it (the caches of [`Shared`](super::elements::shapes::Shared),
//! the parsed formulas, a conversion of a style, what is made once of a row with long texts), so that an ordinary read says what the other one would hold of the same file ([`crate::ReadCost::package_data_bytes`]).

mod given_back;
mod trees;

use super::parts::Weight;
use super::{ITEM_BYTES, Reader};
use crate::error::{LimitKind, OdgError};
use crate::index::PageRead;
use trees::Trees;

/// What a read holds of the shapes (see the module documentation).
#[derive(Default)]
pub(super) struct ShapesHeld {
    /// A shape is let go of once the element of the page it came with has been read.
    none_kept: bool,
    /// The shape being read is let go of once what it says of itself has been noted.
    noting: bool,
    /// The shapes held at present.
    now: u64,
    /// The items of the shapes that a read in parts let go of.
    let_go: u64,
    /// The items held for the shapes read after the one that needed them first, but for the parsed formulas ([`Forms::kept_bytes`](super::values::cells::Forms::kept_bytes)).
    for_later: u64,
    /// All the items that the read gave back ([`Reader::give_back`]).
    given_back: u64,
    /// The trees that the read holds beside the drawing.
    trees: Trees,
}

/// Where the counts stand before a child element of a page is read.
#[derive(Clone, Copy)]
pub(in crate::read) struct ChildStart {
    charged: u64,
    media_bytes: u64,
    for_later: u64,
    formula_bytes: usize,
    held: u64,
}

impl Reader<'_> {
    /// Makes the read let go of each shape once the element of the page it came with has been read.
    pub(super) fn keep_no_shapes(&mut self) {
        self.shapes.none_kept = true;
    }

    /// Whether the shapes read go into the model: the one being read, while one is.
    pub(crate) fn keeps_shapes(&self) -> bool {
        !self.shapes.none_kept && !self.shapes.noting
    }

    /// A shape that will be let go of is read next. Gives the shapes held before it, for [`Reader::let_go_of_noted`].
    pub(in crate::read) fn begins_noted(&mut self) -> u64 {
        self.shapes.noting = true;
        self.shapes.now
    }

    /// The shape begun when `held` were held has been let go of, with its members.
    pub(in crate::read) fn let_go_of_noted(&mut self, held: u64) {
        self.shapes.noting = false;
        self.shapes.now = held;
    }

    /// The shapes held at present.
    pub(in crate::read) fn shapes_held(&self) -> u64 {
        self.shapes.now
    }

    /// Shapes that weigh `weight` have been let go of, but for what `stays` of their items.
    pub(in crate::read) fn lets_go_of(&mut self, weight: Weight, stays: u64) {
        self.shapes.now = self.shapes.now.saturating_sub(weight.shapes);
        self.shapes.let_go = self.shapes.let_go.saturating_add(weight.items.saturating_sub(stays));
    }

    /// The items of the shapes that a read in parts let go of: what is held is those taken but for these.
    pub(in crate::read) fn items_let_go(&self) -> u64 {
        self.shapes.let_go
    }

    /// All that is held at present: the items taken but for those let go of, and the trees.
    fn items_held(&self) -> u64 {
        self.report.work.items.saturating_sub(self.shapes.let_go).saturating_add(self.trees_held())
    }

    /// The room that a decode of something the codec reads is given to spend, before it builds anything: what is left of the items a read may take, and of those it may hold at once.
    pub(crate) fn items_room(&self) -> usize {
        self.items_left.min(usize::try_from(self.may_still_hold()).unwrap_or(usize::MAX))
    }

    /// The cap that leaves a decode no more than [`Reader::items_room`]: that of the items held at once, or that of all that a read may take.
    pub(crate) fn cap_of_the_room(&self) -> u64 {
        (if self.may_still_hold() <= self.items_left as u64 { self.limits.max_held_items } else { self.limits.max_items }) as u64
    }

    /// The items that may be held beside all that is ([`Limits::max_held_items`](crate::Limits::max_held_items)).
    fn may_still_hold(&self) -> u64 {
        (self.limits.max_held_items as u64).saturating_sub(self.items_held())
    }

    /// Refuses `n` items more that would be held past [`Limits::max_held_items`](crate::Limits::max_held_items).
    pub(super) fn may_hold(&self, n: usize) -> Result<(), OdgError> {
        let max = self.limits.max_held_items as u64;
        if self.items_held().saturating_add(n as u64) > max { Err(OdgError::Limit { kind: LimitKind::Items, max }) } else { Ok(()) }
    }

    /// A shape has been made, and is held until its element is let go of.
    pub(in crate::read) fn holds_shape(&mut self) {
        self.shapes.now = self.shapes.now.saturating_add(1);
        self.report.work.shapes_built = self.report.work.shapes_built.saturating_add(1);
        self.report.work.most_shapes_held = self.report.work.most_shapes_held.max(self.shapes.now);
    }

    /// What `items` pay for is held for the shapes read after this one, and not let go of with it. More than what is held may be said, and never less.
    pub(crate) fn holds_for_later(&mut self, items: usize) {
        self.shapes.for_later = self.shapes.for_later.saturating_add(items as u64);
    }

    /// The counts before a child element of a page is read, for [`Reader::child_done`].
    pub(in crate::read) fn child_start(&self) -> ChildStart {
        ChildStart {
            charged: self.charged(),
            media_bytes: self.report.work.media_bytes,
            for_later: self.shapes.for_later,
            formula_bytes: self.forms.kept_bytes(),
            held: self.shapes.now,
        }
    }

    /// The child element of a page begun at `start` has been read: what it cost is let go of with it, but for what is held for later. A read that keeps the shapes counts the same. Gives what the
    /// child cost, for the index's entry of the page.
    pub(in crate::read) fn child_done(&mut self, start: ChildStart) -> PageRead {
        let let_go = self.let_go_since(start);
        let items = self.charged().saturating_sub(start.charged);
        let tree_nodes = self.most_tree_nodes();
        let work = &mut self.report.work;
        work.shape_items = work.shape_items.saturating_add(let_go);
        work.largest_shape_items = work.largest_shape_items.max(let_go);
        if self.shapes.none_kept {
            self.shapes.now = start.held;
        }
        let media_bytes = self.report.work.media_bytes.saturating_sub(start.media_bytes);
        PageRead { items, let_go, largest: let_go, tree_nodes, media_bytes, ..PageRead::default() }
    }

    /// What is made for a page of its children, once all of them have been read, was charged between `start` and now: the figures of no child, and of the page all the same.
    pub(in crate::read) fn page_done(&self, start: ChildStart) -> PageRead {
        PageRead { items: self.charged().saturating_sub(start.charged), ..PageRead::default() }
    }

    /// The items taken since `start`, but for those of what is held for later: what is let go of with all that was made since.
    pub(in crate::read) fn let_go_since(&self, start: ChildStart) -> u64 {
        let formulas = self.forms.kept_bytes().saturating_sub(start.formula_bytes).div_ceil(ITEM_BYTES);
        let for_later = self.shapes.for_later.saturating_sub(start.for_later).saturating_add(formulas as u64);
        self.charged().saturating_sub(start.charged).saturating_sub(for_later)
    }

    /// The items taken so far, with those of the formulas parsed since the last charge.
    fn charged(&self) -> u64 {
        self.report.work.items.saturating_add(self.forms.unpaid().div_ceil(ITEM_BYTES) as u64)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/read/shapes_held/tests.rs"]
mod tests;

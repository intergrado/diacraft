//! What a read in parts makes of the shapes of the pages as it meets them.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::Shape;
use diacraft_doc::package::EntryBytes;

use super::hands::Hands;
use super::outliner::Outliner;
use crate::error::OdgError;
use crate::index::{PageShapes, PageSource};
use crate::read::Reader;
use crate::read::member_read::{Asked, WordsOutput};

/// What a read in parts makes of the shapes of the pages as it meets them: an outline of each stays on the page, and the shape is let go of, or handed over.
pub(in crate::read) struct Taking<'c> {
    outliner: Outliner,
    orders: Vec<(PageSource, Vec<usize>)>,
    /// How many of the links that the index of the page being read says of a shape's master belong to the shapes taken: of those left out, and of those a title may come by.
    seen: (usize, usize),
    /// What the names that the shapes taken say of the package weigh, but for those that their outlines say.
    names: EntryBytes,
    /// `None` for a read that asks for no shape.
    hands: Option<Hands<'c>>,
    /// What a writer asks of each shape. `None` for any other read.
    asked: Option<Asked<'c>>,
}

/// What a shape read whole holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::read) struct Weight {
    /// The items that are let go of with it.
    pub(in crate::read) items: u64,
    /// The shapes, itself and all that is in it.
    pub(in crate::read) shapes: u64,
}

impl<'c> Taking<'c> {
    /// Each shape is let go of.
    pub(super) fn outlines() -> Taking<'c> {
        Taking { outliner: Outliner::default(), orders: Vec::new(), seen: (0, 0), names: EntryBytes::default(), hands: None, asked: None }
    }

    /// Each shape is let go of once it has given what is `asked`.
    pub(in crate::read) fn asking(asked: Asked<'c>) -> Taking<'c> {
        Taking { asked: Some(asked), ..Taking::outlines() }
    }

    /// Each shape goes to `hands`.
    pub(super) fn shapes(hands: Hands<'c>) -> Taking<'c> {
        Taking { hands: Some(hands), ..Taking::outlines() }
    }

    /// DiaCraft's document file `root` is known, and no page is read yet.
    pub(in crate::read) fn names_in(&mut self, root: &El) {
        self.outliner.names_in(root);
    }

    /// Takes `shape`, which stands on the page of `index` as the plain read has it there. Gives the outline that stays in its place.
    pub(in crate::read) fn take(&mut self, r: &mut Reader<'_>, shape: Arc<Shape>, weight: Weight, index: &PageShapes) -> Result<Shape, OdgError> {
        let left_out = index.stale_links().iter().skip(self.seen.0).map(|(id, _)| *id);
        let linked: HashSet<u32> = left_out.chain(index.given_alt().iter().skip(self.seen.1).map(|given| given.id)).collect();
        self.seen = (index.stale_links().len(), index.given_alt().len());
        if let Some(asked) = &mut self.asked {
            asked.take(r, &shape, index)?;
        }
        let (outline, stays) = self.outliner.of(&shape, &linked);
        self.names = self.names.and(EntryBytes::of(&shape).without(EntryBytes::of(&outline)));
        match &mut self.hands {
            Some(hands) => hands.take(r, shape, (weight, stays), index)?,
            None => r.lets_go_of(weight, stays),
        }
        Ok(outline)
    }

    /// Every shape of the page of `index` has been taken.
    pub(in crate::read) fn page_ends(&mut self, r: &mut Reader<'_>, index: &PageShapes) -> Result<(), OdgError> {
        self.seen = (0, 0);
        self.hands.as_mut().map_or(Ok(()), |hands| hands.page_ends(r, index))
    }

    /// The shapes of the page `source` stand in this order: of each that is no marker, its number among those met.
    pub(in crate::read) fn in_order(&mut self, source: PageSource, order: Vec<usize>) {
        self.orders.push((source, order));
    }

    /// What the names of the shapes taken weigh in the note of the drawing ([`diacraft_doc::package::NamedLeads`]).
    pub(in crate::read) fn names_let_go(&self) -> EntryBytes {
        self.names
    }

    pub(super) fn into_orders(self) -> Vec<(PageSource, Vec<usize>)> {
        self.orders
    }

    /// The formatting of the words that a writer asked for.
    pub(in crate::read) fn into_words(self) -> Vec<WordsOutput> {
        self.asked.map(Asked::into_words).unwrap_or_default()
    }

    /// Whether what took the shapes stopped the read.
    pub(super) fn was_stopped(&self) -> bool {
        self.hands.as_ref().is_some_and(Hands::was_stopped)
    }
}

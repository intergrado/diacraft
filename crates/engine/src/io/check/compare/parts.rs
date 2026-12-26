//! The comparison with a file that is read in parts ([`diacraft_odg::read_parts`]): the drawing is held, and of the file all but the shapes of its pages, and one part of those at a time.
//!
//! **The walk is that of a file at hand** (`Compare::run`), in another order: a page is begun when its first part comes, by the roll of its shapes, which says which stand for which; the shapes of each
//! part are compared as it comes; and what the page asks of all its shapes, its connections, is asked when the next page is begun. What is beside the pages comes last. A class counts the same
//! either way.
//!
//! **A part is a document of its own**: the file without its shapes, with those of the part as the one list of the page. A path to a shape of the file is a path in the part.

mod pairing;

use std::collections::{HashMap, HashSet};
use std::ops::ControlFlow;
use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{Owner, Resolver, ShapeList};
use diacraft_odg::{PageRoll, ShapesPart};

use super::super::meter::Stop;
use super::held_styles::NamedInFile;
use super::shape::leads;
use super::{Compare, Job, PagePlaces, items_in, items_of, steps_for};
pub(super) use pairing::{Places, heads};

use pairing::Head;

/// What is kept of the parts that were compared, for what the whole file is asked for.
pub(super) struct Seen<'d> {
    /// The shapes of each page of the file.
    pub(super) rolls: &'d [PageRoll],
    /// The names of styles and of definitions that the drawing asks for ([`Compare::asks_for`]), and those of them that the shapes of the file have.
    pub(super) asked: HashSet<&'d str>,
    pub(super) named: NamedInFile<'d>,
    pub(super) upkept: HashSet<&'d str>,
}

/// A comparison whose file comes in parts.
pub(crate) struct InParts<'d> {
    walk: Compare<'d, 'd>,
    /// The maps by `ID` of the file's style sheets and pages, which every part has.
    maps: (ById, ById),
    pages: PagePlaces,
    /// The items that the drawing and what was read of the file hold.
    items: u64,
    begun: Vec<bool>,
    in_hand: Option<PageInHand>,
    /// The comparison is past the steps it may take.
    stopped: bool,
}

/// The page whose parts come.
struct PageInHand {
    at: usize,
    /// For each place in the file's roll, the place of the drawing's shape that it stands for.
    stands_for: Vec<Option<usize>>,
}

/// A map by `ID` of the style sheets or the pages of the file: the place of each.
type ById = Rc<HashMap<u32, usize>>;

impl<'d> InParts<'d> {
    /// `walk`, a comparison with the file without its shapes, as one with a file whose pages have the shapes of `rolls`.
    pub(crate) fn new(mut walk: Compare<'d, 'd>, rolls: &'d [PageRoll]) -> InParts<'d> {
        let pages = walk.page_places();
        walk.parts = Some(Seen { rolls, asked: walk.asks_for(), named: NamedInFile::default(), upkept: HashSet::new() });
        InParts {
            maps: Resolver::style_page_maps(walk.after),
            items: items_of(walk.before).saturating_add(items_of(walk.after)),
            begun: vec![false; walk.before.pages.len()],
            stopped: pages.is_err(),
            pages: pages.unwrap_or_default(),
            in_hand: None,
            walk,
        }
    }

    /// Compares the shapes of `part` with those of the drawing. Breaks when the comparison is past its steps.
    pub(crate) fn part(&mut self, part: ShapesPart) -> ControlFlow<()> {
        self.stopped = self.stopped || self.compare(part).is_err();
        if self.stopped { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
    }

    /// All parts have come: compares what is left, and gives the comparison and whether it could be finished.
    pub(crate) fn finish(mut self) -> (Compare<'d, 'd>, Result<(), Stop>) {
        let ran = if self.stopped { Err(Stop) } else { self.rest() };
        (self.walk, ran)
    }

    fn rest(&mut self) -> Result<(), Stop> {
        self.page_ends()?;
        for at in 0..self.begun.len() {
            if self.begun.get(at) == Some(&false) {
                self.page_begins(at)?;
                self.page_ends()?;
            }
        }
        self.walk.pages_beyond()?;
        self.walk.beside_the_pages()
    }

    /// Begins the page at `at`: what it says beside its shapes, which of its shapes stand for one another, and those of the drawing that the file has none for.
    fn page_begins(&mut self, at: usize) -> Result<(), Stop> {
        if let Some(begun) = self.begun.get_mut(at) {
            *begun = true;
        }
        let walk = &mut self.walk;
        let (Some(before), Some(after)) = (walk.before.pages.get(at), walk.after.pages.get(at)) else { return Ok(()) };
        walk.page_begins(before, after, &self.pages)?;
        walk.leads_of_drawing((before.part_name.as_deref(), &before.ext, &before.shapes))?;
        let roll = walk.parts.as_ref().and_then(|seen| seen.rolls.get(at)).map_or(&[][..], PageRoll::heads);
        let found: Vec<Head<'_>> = roll.iter().map(Head::in_roll).collect();
        let paired = walk.pair(&heads(&before.shapes), &found)?;
        for shape in paired.lost.iter().filter_map(|at| before.shapes.get(*at)) {
            walk.whole(shape, true)?;
        }
        walk.drawn_order(&before.shapes, &paired.pairs)?;
        let mut stands_for = vec![None; roll.len()];
        for (wanted, place) in paired.pairs {
            if let Some(slot) = stands_for.get_mut(place) {
                *slot = Some(wanted);
            }
        }
        self.in_hand = Some(PageInHand { at, stands_for });
        Ok(())
    }

    fn page_ends(&mut self) -> Result<(), Stop> {
        let Some(hand) = self.in_hand.take() else { return Ok(()) };
        let walk = &mut self.walk;
        let (Some(before), Some(after)) = (walk.before.pages.get(hand.at), walk.after.pages.get(hand.at)) else { return Ok(()) };
        walk.page_ends(before, after)
    }

    fn compare(&mut self, part: ShapesPart) -> Result<(), Stop> {
        // (A page that the drawing does not have is told of as a page.)
        if part.page >= self.begun.len() {
            return Ok(());
        }
        if self.in_hand.as_ref().is_none_or(|hand| hand.at != part.page) {
            self.page_ends()?;
            self.page_begins(part.page)?;
        }
        let Some(hand) = &self.in_hand else { return Ok(()) };
        self.items = self.items.saturating_add(items_in(vec![&part.shapes]));
        self.walk.meter.allow(steps_for(self.items));
        let file = self.walk.after;
        let mut doc = file.clone();
        if let Some(page) = doc.pages.get_mut(part.page) {
            Arc::make_mut(page).shapes = part.shapes.clone();
        }
        let idle = Compare::new(self.walk.before, file, false, 0);
        let mut walk = std::mem::replace(&mut self.walk, idle).over(Resolver::sharing(&doc, &self.maps));
        let compared = walk.shapes_of_part(&part, &hand.stands_for);
        self.walk = walk.over(Resolver::sharing(file, &self.maps));
        compared
    }
}

impl<'d, 'p> Compare<'d, 'p> {
    /// This comparison with what the cells of the file resolve to asked of `file`.
    fn over<'f>(self, file: Resolver<'f>) -> Compare<'d, 'f> {
        Compare { file_resolver: file.into(), members: self.members.of_a_part(), leads: leads::of_a_part(self.leads), ..self }
    }

    /// The shapes of a part of a page of the file against the drawing's that they stand for (`stands_for`, by their places in the roll of the page).
    fn shapes_of_part(&mut self, part: &'p ShapesPart, stands_for: &[Option<usize>]) -> Result<(), Stop> {
        let (Some(before), Some(after)) = (self.before.pages.get(part.page), self.after.pages.get(part.page)) else { return Ok(()) };
        // (The list of the pages is copied for each part, and the map of the masters is made anew.)
        self.step(self.after.masters.len().saturating_add(self.after.pages.len()))?;
        self.names_of_part(&part.shapes, after.background)?;
        self.leads_of_file((after.part_name.as_deref(), &after.ext, &part.shapes))?;
        let mut pairs = Vec::with_capacity(part.places.len());
        for (at, (place, shape)) in part.places.iter().zip(part.shapes.iter()).enumerate() {
            match stands_for.get(*place).copied().flatten() {
                Some(wanted) => pairs.push((wanted, at)),
                None => self.whole(shape, false)?,
            }
        }
        self.shapes_of(Job {
            before: &before.shapes,
            after: &part.shapes,
            pairs: Some(pairs),
            owners: (Owner::Page(before.id), Owner::Page(after.id)),
            paths: (Vec::new(), Vec::new()),
            inside: false,
        })
    }

    /// The names that the shapes of the file are asked for once they are compared: those of the drawing's styles and definitions that a save into the file may leave to its shapes.
    fn asks_for(&self) -> HashSet<&'d str> {
        let Some(held) = self.before.ext.get().map(|ext| &ext.odf) else { return HashSet::new() };
        let definitions = held.definitions.iter().filter(|definition| self.may_be_upkeep(definition)).map(|definition| &*definition.name);
        definitions.chain(super::held_styles::asked_of_the_shapes(&held.styles)).collect()
    }

    /// Notes which of those names the shapes of a part have. A comparison that asks for none looks for none.
    fn names_of_part(&mut self, shapes: &ShapeList, background: bool) -> Result<(), Stop> {
        let Some(mut seen) = self.parts.take() else { return Ok(()) };
        let noted = if seen.asked.is_empty() {
            Ok(())
        } else {
            self.styles_of_part(shapes, seen.named.of_part(background), &seen.asked)
                .and_then(|()| self.upkept_of_part(shapes, &mut seen.upkept, &seen.asked))
        };
        self.parts = Some(seen);
        noted
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/parts/tests.rs"]
mod tests;

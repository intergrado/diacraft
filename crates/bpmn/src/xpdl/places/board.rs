//! Where everything of a package stands, as far as the rules before have worked it out.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use super::boxes::turn;
use super::spot::Spot;
use crate::geometry::{Extent, USUAL_UNITS};
use crate::model::Point;
use crate::notes::xpdl_class;
use crate::raw::{Bounds, Origin, Raw, RawEdge};
use crate::xpdl::given::{Given, Number};

/// The width of the strip of a pool's name, in inches.
const STRIP: f64 = 0.3;

/// The least thickness of a lane that is made, in inches.
const LANE: f64 = 1.25;

/// The length of a pool that nothing stands in, in inches.
const POOL: f64 = 7.2677;

/// The space between what stands one under the next, in inches.
const GAP: f64 = 0.5;

/// Where everything of a package stands, as far as the rules before have worked it out. Lengths are in the units of the file.
pub(super) struct Board<'g, 'a> {
    pub(super) raw: &'g mut Raw<'a>,
    pub(super) given: &'g Given<'a>,
    /// The units in an inch.
    pub(super) units: f64,
    /// The program whose places are used.
    pub(super) tool: Option<&'a str>,
    /// The names of the pages.
    pub(super) pages: Vec<Arc<str>>,
    /// The first page with each name and each id.
    pub(super) named: HashMap<&'g str, usize>,
    /// Whether a shape on each page has a place. A page without one is laid out.
    pub(super) is_placed: Vec<bool>,
    /// Beside the lists of [`Given`].
    pub(super) pools: Vec<Spot<'a>>,
    pub(super) lanes: Vec<Spot<'a>>,
    pub(super) nodes: Vec<Spot<'a>>,
    /// For each lane of [`Raw::lanes`], its place in [`Given::lanes`].
    pub(super) leaves: Vec<usize>,
    /// The pool that shows each process.
    pub(super) showing: Vec<Option<usize>>,
    /// Whether the content of each set is drawn.
    pub(super) is_open: Vec<bool>,
    /// The shapes that are drawn open, those round others first.
    pub(super) expanded: Vec<usize>,
    /// The connectors of the pages, each with its page.
    pub(super) edges: Vec<(usize, RawEdge<'a>)>,
    pub(super) readings: BTreeSet<Reading>,
}

/// A way to read places that is not the standard's, in the order of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Reading {
    ByMiddle,
    LanesFromPool,
    StepsFromLane,
    LanesWithoutPlace,
    StepsFromBlock,
}

impl<'g, 'a> Board<'g, 'a> {
    pub(super) fn new(raw: &'g mut Raw<'a>, given: &'g Given<'a>) -> Board<'g, 'a> {
        let mut showing = vec![None; raw.processes.len()];
        for (at, pool) in given.pools.iter().enumerate() {
            if let Some(shown) = pool.process.and_then(|process| showing.get_mut(process)) {
                *shown = Some(at);
            }
        }
        let mut leaves = vec![0; raw.lanes.len()];
        for (at, lane) in given.lanes.iter().enumerate() {
            if let Some(leaf) = lane.drawn.and_then(|drawn| leaves.get_mut(drawn)) {
                *leaf = at;
            }
        }
        Board {
            raw,
            given,
            units: units(given.per_millimeter).0,
            tool: None,
            pages: Vec::new(),
            named: HashMap::new(),
            is_placed: Vec::new(),
            pools: Vec::new(),
            lanes: Vec::new(),
            nodes: Vec::new(),
            leaves,
            showing,
            is_open: vec![false; given.sets.len()],
            expanded: Vec::new(),
            edges: Vec::new(),
            readings: BTreeSet::new(),
        }
    }

    /// The width of the strip of a pool's name.
    pub(super) fn strip(&self) -> f64 {
        STRIP * self.units
    }

    /// The least thickness of a lane that is made.
    pub(super) fn lane(&self) -> f64 {
        LANE * self.units
    }

    /// The length of a pool that nothing stands in and that has no other beside it.
    pub(super) fn pool(&self) -> f64 {
        POOL * self.units
    }

    /// The space between what stands one under the next.
    pub(super) fn gap(&self) -> f64 {
        GAP * self.units
    }

    /// Finds the pages that a shape which is drawn has a place on.
    pub(super) fn mark_placed(&mut self) {
        let mut is_placed = vec![false; self.pages.len()];
        for (at, spot) in self.nodes.iter().enumerate().filter(|(_, spot)| spot.corner.is_some()) {
            if self.is_drawn(at)
                && let Some(is_placed) = spot.page.and_then(|page| is_placed.get_mut(page))
            {
                *is_placed = true;
            }
        }
        self.is_placed = is_placed;
    }

    /// Counts how the places were read, when a page has any.
    pub(super) fn tell(&mut self) {
        if !self.is_placed.contains(&true) {
            return;
        }
        let (units, said) = units(self.given.per_millimeter);
        self.raw.notes.add(xpdl_class::UNITS_USED, &format!("{}: {said}", (units * 100.0).round() / 100.0));
        for reading in &self.readings {
            let words = match reading {
                Reading::ByMiddle => "steps by their middle",
                Reading::LanesFromPool => "lanes from their pool",
                Reading::StepsFromLane => "steps from their lane",
                Reading::LanesWithoutPlace => "lanes without a place",
                Reading::StepsFromBlock => "steps from their sub-process",
            };
            self.raw.notes.add(xpdl_class::PLACES_READ, words);
        }
    }

    /// The page an entry names: by the id of one that the file lists, else by the text of a page.
    pub(super) fn page_of(&self, listed: Option<usize>, name: Option<&str>) -> Option<usize> {
        listed.or_else(|| self.named.get(name?).copied())
    }

    /// Whether the pool at `pool` is drawn as one.
    pub(super) fn is_framed(&self, pool: usize) -> bool {
        self.raw.participants.get(pool).is_some_and(|pool| !pool.is_left_out)
    }

    pub(super) fn is_vertical(&self, pool: usize) -> bool {
        self.given.pools.get(pool).is_some_and(|pool| pool.is_vertical)
    }

    /// Whether `spot` is on a page whose shapes have places.
    pub(super) fn is_on_placed_page(&self, spot: Option<&Spot<'_>>) -> bool {
        spot.and_then(|spot| spot.page).and_then(|page| self.is_placed.get(page)) == Some(&true)
    }

    /// Whether the shape at `node` is a step: an activity, an event or a gateway.
    pub(super) fn is_step(&self, node: usize) -> bool {
        matches!(self.raw.origin(node), Some(Origin::Step | Origin::Boundary))
    }

    /// Whether the shape at `node` is drawn: the file does not hide it, and the set it is in, if any, is open.
    pub(super) fn is_drawn(&self, node: usize) -> bool {
        let is_shown = self.given.nodes.get(node).is_some_and(|node| node.set.is_none_or(|set| self.is_open.get(set) == Some(&true)));
        is_shown && self.raw.nodes.get(node).is_some_and(|node| !node.is_left_out && node.origin != Origin::DataStore)
    }

    /// The pool the shape at `node` stands in, and the lane when it names one. A shape that is no step stands in one by the lane it names alone, and what is in a set stands in its block.
    pub(super) fn home(&self, node: usize) -> Option<(usize, Option<usize>)> {
        if self.given.nodes.get(node)?.set.is_some() {
            return None;
        }
        if let Some(lane) = self.nodes.get(node)?.lane() {
            return Some((self.given.lanes.get(lane)?.pool, Some(lane)));
        }
        let process = self.raw.nodes.get(node).filter(|_| self.is_step(node))?.inside.process?;
        Some((self.showing.get(process).copied()??, None))
    }

    /// What stands in each pool and is on its page, with the lane it names.
    pub(super) fn members(&self) -> Vec<Vec<(usize, Option<usize>)>> {
        let mut members = vec![Vec::new(); self.pools.len()];
        for (at, spot) in self.nodes.iter().enumerate().filter(|(at, _)| self.is_drawn(*at)) {
            let Some((pool, lane)) = self.home(at) else { continue };
            if self.pools.get(pool).is_some_and(|pool| pool.page == spot.page)
                && let Some(members) = members.get_mut(pool)
            {
                members.push((at, lane));
            }
        }
        members
    }

    /// The lanes the pool at `pool` is drawn with, as places in the list of all lanes.
    pub(super) fn lanes_of(&self, pool: usize) -> Vec<usize> {
        let lanes = self.given.pools.get(pool).map_or(&[][..], |pool| pool.lanes.as_slice());
        lanes.iter().copied().filter(|lane| self.is_lane_drawn(*lane)).collect()
    }

    /// Whether the lane at `lane` is drawn: it holds no other, and neither it nor its pool's frame is left out.
    pub(super) fn is_lane_drawn(&self, lane: usize) -> bool {
        let drawn = self.given.lanes.get(lane).and_then(|lane| lane.drawn);
        drawn.and_then(|drawn| self.raw.lanes.get(drawn)).is_some_and(|lane| !lane.is_left_out)
    }

    /// The length of the longest pool with a place on each page.
    pub(super) fn longest(&self) -> Vec<f64> {
        let mut longest = vec![0.0_f64; self.pages.len()];
        for (at, spot) in self.pools.iter().enumerate().filter(|(at, _)| self.is_framed(*at)) {
            if let Some((longest, bounds)) = spot.page.and_then(|page| longest.get_mut(page)).zip(spot.bounds()) {
                *longest = longest.max(turn((bounds.width, bounds.height), self.is_vertical(at)).0);
            }
        }
        longest
    }

    /// The box round what is drawn on each page and has a place, less the shapes in `passed`.
    pub(super) fn extents(&self, passed: &HashSet<usize>) -> Vec<Extent> {
        let mut extents = vec![Extent::default(); self.pages.len()];
        for (at, spot) in self.nodes.iter().enumerate() {
            if self.is_drawn(at) && !passed.contains(&at) {
                take(&mut extents, spot.page, spot.bounds());
            }
        }
        for (at, spot) in self.pools.iter().enumerate().filter(|(at, _)| self.is_framed(*at)) {
            take(&mut extents, spot.page, spot.bounds());
            for lane in self.lanes_of(at) {
                take(&mut extents, spot.page, self.lanes.get(lane).and_then(Spot::bounds));
            }
        }
        extents
    }
}

/// The corner of what stands under all that `extent` holds, `gap` from it and at its left edge.
pub(super) fn under(extent: &Extent, gap: f64) -> Point {
    extent.bounds().map_or((0.0, 0.0), |bounds| (bounds.x, bounds.y + bounds.height + gap))
}

/// Takes `bounds` into the box of the page `page`.
fn take(extents: &mut [Extent], page: Option<usize>, bounds: Option<Bounds>) {
    if let Some((extent, bounds)) = page.and_then(|page| extents.get_mut(page)).zip(bounds) {
        extent.take_box(&bounds);
    }
}

/// The units in an inch of a file that gives so many to a millimetre, and why it is these.
fn units(per_millimeter: Number) -> (f64, &'static str) {
    match per_millimeter {
        Number::Is(value) if (1.0..=10_000.0).contains(&(value * 25.4)) => (value * 25.4, "file"),
        Number::Missing => (USUAL_UNITS, "not given"),
        _ => (USUAL_UNITS, "not usable"),
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/bpmn/src/xpdl/places/board/kani_proofs.rs"]
mod kani_proofs;

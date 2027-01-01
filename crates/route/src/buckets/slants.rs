//! The slanted legs of a page's wires, in buckets of their own: the search keeps off level and upright legs only, and these tell which wire a box lies on.

use std::collections::BTreeMap;

use crate::geom::{EPS, Point, Rect};
use crate::work::{Step, Work};

use super::index::Index;
use super::{MAX_QUERY_VISITS, outgrown, widest_bucket};

/// The most buckets a leg may be long before it is one of the big entries every query looks at.
const MOST_PIECES: u32 = 64;
/// The most buckets a leg is long on average when the buckets are made, so that what they hold is bounded by the number of legs.
const MOST_PIECES_ON_AVERAGE: f64 = 16.0;

/// The slanted legs of a page's wires, each in the buckets it passes and in none its box covers beside it.
#[derive(Clone, Debug)]
pub(super) struct Slants {
    by_wire: BTreeMap<u32, Vec<(Point, Point)>>,
    /// The pieces of the legs, by the `id` of their wire.
    index: Index,
    cell: f64,
    live: usize,
    /// The [`weight`] of the legs in the buckets, now and when the buckets were made.
    pieces: usize,
    built_for: usize,
}

impl Slants {
    pub(super) fn none() -> Slants {
        Slants { by_wire: BTreeMap::new(), index: Index::new(1.0), cell: 1.0, live: 0, pieces: 0, built_for: 0 }
    }

    /// How many legs are kept.
    pub(super) fn len(&self) -> usize {
        self.live
    }

    /// Keeps `legs` as those of the wire `id`, which has none, and puts them in no bucket yet.
    pub(super) fn keep(&mut self, id: u32, legs: Vec<(Point, Point)>) {
        if !legs.is_empty() {
            self.live = self.live.saturating_add(legs.len());
            self.by_wire.insert(id, legs);
        }
    }

    /// Puts the legs kept for the wire `id` in the buckets. Those are made again first when they would hold too many pieces, so that legs far longer than the ones before them do not fill them.
    pub(super) fn bucket(&mut self, id: u32) {
        let Some(legs) = self.by_wire.get(&id) else { return };
        let with_these = self.pieces.saturating_add(weight(legs, self.cell));
        if outgrown(with_these, self.built_for) {
            self.rebuild();
            return;
        }
        for piece in legs.iter().flat_map(|leg| pieces(*leg, self.cell)) {
            self.index.insert(id, &piece);
        }
        self.pieces = with_these;
    }

    /// Takes out the legs of the wire `id`.
    pub(super) fn remove(&mut self, id: u32) {
        let Some(old) = self.by_wire.remove(&id) else { return };
        self.live = self.live.saturating_sub(old.len());
        self.pieces = self.pieces.saturating_sub(weight(&old, self.cell));
        for piece in old.iter().flat_map(|leg| pieces(*leg, self.cell)) {
            self.index.remove(id, &piece);
        }
        if outgrown(self.pieces, self.built_for) {
            self.rebuild();
        }
    }

    /// Makes the buckets again for the legs there are: a bucket is as long as a leg is on average, or as [`widest_bucket`] says where that is less.
    pub(super) fn rebuild(&mut self) {
        let boxes = || self.by_wire.values().flatten().map(|(a, b)| Rect::of(*a, *b));
        let Some(extent) = boxes().reduce(|all, one| all.union(&one)) else {
            *self = Slants::none();
            return;
        };
        let count = f64::from(u32::try_from(self.live).unwrap_or(u32::MAX).max(1));
        let mean = boxes().map(|r| r.width().max(r.height())).sum::<f64>() / count;
        self.cell = widest_bucket(&extent, self.live).min(mean).max(mean / MOST_PIECES_ON_AVERAGE).max(1.0e-6);
        self.index = Index::new(self.cell);
        for (id, legs) in &self.by_wire {
            for piece in legs.iter().flat_map(|leg| pieces(*leg, self.cell)) {
                self.index.insert(*id, &piece);
            }
        }
        self.pieces = self.by_wire.values().map(|legs| weight(legs, self.cell)).sum();
        self.built_for = self.pieces;
    }

    /// The `id`s of the wires with a slanted leg that meets `window`, in order: the legs of each wire the buckets name are tested, each a step of `work` as each entry is.
    pub(super) fn meeting(&self, window: &Rect, work: &mut Work) -> Vec<u32> {
        let wires = self.by_wire.len();
        let mut ids = Vec::new();
        let cut = self.index.gather(window, work, &mut ids, MAX_QUERY_VISITS.min(wires));
        // A wide window can hold more pieces than there are wires: every wire is looked at then, once.
        if cut && wires <= MAX_QUERY_VISITS {
            ids = self.by_wire.keys().copied().collect();
        }
        ids.retain(|id| {
            let Some(legs) = self.by_wire.get(id) else { return false };
            if !work.charge_for(Step::Visit, legs.len() as u64) {
                return false;
            }
            work.walk(Step::Visit, legs.len() as u64);
            legs.iter().any(|(a, b)| window.meets_leg(*a, *b))
        });
        ids
    }
}

/// How many pieces no longer than a bucket the leg from `a` to `b` is cut into; `None` for more than [`MOST_PIECES`].
fn cuts((a, b): (Point, Point), cell: f64) -> Option<u32> {
    let long = (b.x - a.x).abs().max((b.y - a.y).abs());
    (1..=MOST_PIECES).find(|n| long <= cell * f64::from(*n))
}

/// What `legs` count for in the buckets: the pieces of each, and [`MOST_PIECES`] for a big entry, which every query looks at.
fn weight(legs: &[(Point, Point)], cell: f64) -> usize {
    legs.iter().map(|leg| cuts(*leg, cell).unwrap_or(MOST_PIECES) as usize).sum()
}

/// The boxes a leg is in the buckets by: one round each of its pieces. A leg of more than [`MOST_PIECES`] has one box, which covers so many buckets that it is a big entry.
fn pieces((a, b): (Point, Point), cell: f64) -> impl Iterator<Item = Rect> {
    let count = cuts((a, b), cell).unwrap_or(1);
    let at = move |k: u32| {
        let along = f64::from(k) / f64::from(count);
        Point::new(a.x + (b.x - a.x) * along, a.y + (b.y - a.y) * along)
    };
    (0..count).map(move |k| Rect::of(at(k), at(k + 1)).grown(EPS, EPS))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/route/src/buckets/slants/tests.rs"]
mod tests;

//! The wires of a page, in buckets.

use std::collections::BTreeMap;

use crate::geom::{EPS, Point, Rect};
use crate::work::{Step, Work};

use super::index::Index;
use super::slants::Slants;
use super::{Leg, MAX_QUERY_VISITS, cell_for, outgrown, widest_bucket};

/// The most legs one wire may have, and the most legs all the wires may have: a wire past either is left out and counted.
pub(crate) const MAX_WIRE_LEGS: usize = 4_096;
pub(crate) const MAX_WIRES_LEGS: usize = 400_000;
/// The most buckets one leg may lie in before it is one of the big entries every query looks at.
const MAX_BUCKETS_PER_LEG: i64 = 48;

/// The legs of the other connectors of a page: a route keeps its spacing from them and pays for crossing them.
#[derive(Clone, Debug)]
pub struct Wire {
    pub id: u32,
    /// The legs, each from one point to another. A route knows the level and the upright ones: a slanted leg is left out for it and counted, and [`Wires::slants_meeting`] finds it.
    pub legs: Vec<(Point, Point)>,
    /// The shapes its ends are glued to: two wires that share one are related.
    pub glued: [Option<u32>; 2],
}

/// The wires of a page, in buckets.
#[derive(Clone, Debug)]
pub struct Wires {
    legs: Vec<Option<Leg>>,
    free: Vec<u32>,
    by_wire: BTreeMap<u32, Vec<u32>>,
    index: Index,
    rejected: usize,
    pub(crate) skipped: usize,
    live: usize,
    built_for: usize,
    slants: Slants,
}

impl Wires {
    /// The wires of `list`, bucketed. A wire of more than `MAX_WIRE_LEGS` legs, or past `MAX_WIRES_LEGS` legs in all, is left out and counted, and so is a repeated `id`.
    pub fn new(list: Vec<Wire>) -> Wires {
        let mut me = Wires {
            legs: Vec::new(),
            free: Vec::new(),
            by_wire: BTreeMap::new(),
            index: Index::new(1.0),
            rejected: 0,
            skipped: 0,
            live: 0,
            built_for: 0,
            slants: Slants::none(),
        };
        for w in &list {
            me.add(w);
        }
        me.rebuild();
        me.slants.rebuild();
        me
    }

    /// Adds the legs of `w` to the lists (not to the buckets).
    fn add(&mut self, w: &Wire) -> Vec<u32> {
        let mut slots = Vec::new();
        let there = self.live.saturating_add(self.slants.len());
        if w.legs.len() > MAX_WIRE_LEGS || self.by_wire.contains_key(&w.id) || there.saturating_add(w.legs.len()) > MAX_WIRES_LEGS {
            self.rejected += 1;
            return slots;
        }
        let (legs, skipped) = kept_legs(w);
        self.skipped += skipped;
        self.slants.keep(w.id, slanted_legs(w));
        for leg in legs {
            let slot = match self.free.pop() {
                Some(s) => s,
                None => match u32::try_from(self.legs.len()) {
                    Ok(s) => {
                        self.legs.push(None);
                        s
                    }
                    Err(_) => break,
                },
            };
            if let Some(place) = self.legs.get_mut(slot as usize) {
                *place = Some(leg);
                slots.push(slot);
                self.live += 1;
            }
        }
        self.by_wire.insert(w.id, slots.clone());
        slots
    }

    fn rebuild(&mut self) {
        self.index = Index::reaching(bucket_size(&self.legs), MAX_BUCKETS_PER_LEG);
        for (slot, leg) in self.legs.iter().enumerate() {
            if let (Some(leg), Ok(slot)) = (leg, u32::try_from(slot)) {
                self.index.insert(slot, &leg.rect());
            }
        }
        self.built_for = self.live;
    }

    /// How many wires were left out.
    pub fn rejected(&self) -> usize {
        self.rejected
    }

    /// How many wires are kept.
    pub fn len(&self) -> usize {
        self.by_wire.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_wire.is_empty()
    }

    /// How many legs are kept.
    pub fn leg_count(&self) -> usize {
        self.live
    }

    /// How many slanted legs are kept beside those.
    pub fn slant_count(&self) -> usize {
        self.slants.len()
    }

    /// Puts `new` in the place of the wire `id` (taking it out when `None`).
    pub fn replace(&mut self, id: u32, new: Option<Wire>) {
        if let Some(slots) = self.by_wire.remove(&id) {
            for slot in slots {
                if let Some(Some(old)) = self.legs.get_mut(slot as usize).map(Option::take) {
                    self.index.remove(slot, &old.rect());
                    self.live = self.live.saturating_sub(1);
                }
                self.free.push(slot);
            }
            self.slants.remove(id);
        }
        if let Some(w) = new {
            let slots = self.add(&Wire { id, ..w });
            self.slants.bucket(id);
            for slot in slots {
                if let Some(Some(leg)) = self.legs.get(slot as usize) {
                    let r = leg.rect();
                    self.index.insert(slot, &r);
                }
            }
        }
        if outgrown(self.live, self.built_for) {
            self.compact();
        }
    }

    fn compact(&mut self) {
        let mut remap: BTreeMap<u32, u32> = BTreeMap::new();
        let mut legs = Vec::new();
        for (slot, leg) in self.legs.iter().enumerate() {
            if let (Some(leg), Ok(old), Ok(new)) = (leg, u32::try_from(slot), u32::try_from(legs.len())) {
                remap.insert(old, new);
                legs.push(Some(*leg));
            }
        }
        for slots in self.by_wire.values_mut() {
            *slots = slots.iter().filter_map(|s| remap.get(s).copied()).collect();
        }
        self.legs = legs;
        self.free.clear();
        self.rebuild();
    }

    /// The `id`s of the wires with a level or an upright leg that meets `window`, in order, every visit charged to `work`.
    pub fn meeting(&self, window: &Rect, work: &mut Work) -> Vec<u32> {
        let mut legs = Vec::new();
        self.legs_meeting(window, work, &mut legs);
        let mut ids: Vec<u32> = legs.iter().map(|l| l.wire).collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    /// The `id`s of the wires with a slanted leg that meets `window`, the leg itself and not its box, in order, every visit charged to `work`.
    pub fn slants_meeting(&self, window: &Rect, work: &mut Work) -> Vec<u32> {
        self.slants.meeting(window, work)
    }

    /// The legs that meet `window` into `out`, which is emptied first. `true` when the query was cut.
    pub(crate) fn legs_meeting(&self, window: &Rect, work: &mut Work, out: &mut Vec<Leg>) -> bool {
        self.legs_capped(window, work, out, MAX_QUERY_VISITS)
    }

    /// [`Wires::legs_meeting`] with a visit cap of the caller's. A long leg is an entry in each bucket it lies in, so a wide window can hold more entries than there
    /// are legs: then every leg is looked at, once, when the cap allows that many.
    pub(crate) fn legs_capped(&self, window: &Rect, work: &mut Work, out: &mut Vec<Leg>, cap: usize) -> bool {
        let every = self.legs.len();
        let mut slots = Vec::new();
        let cut = self.index.gather(window, work, &mut slots, cap.min(every));
        out.clear();
        if cut && every <= cap && work.charge_for(Step::Visit, every as u64) {
            work.walk(Step::Visit, every as u64);
            out.extend(self.legs.iter().flatten().filter(|leg| leg.rect().meets(window)).copied());
            return false;
        }
        for slot in slots {
            if let Some(Some(leg)) = self.legs.get(slot as usize)
                && leg.rect().meets(window)
            {
                out.push(*leg);
            }
        }
        cut
    }
}

/// The legs of a wire as they are kept: each level or upright and ordered; the count of those left out (not finite or beyond the limit, a slant, or no length).
fn kept_legs(w: &Wire) -> (Vec<Leg>, usize) {
    let mut out = Vec::new();
    let mut skipped = 0usize;
    for (p, q) in &w.legs {
        let (a, b) = (Point::new(p.x.min(q.x), p.y.min(q.y)), Point::new(p.x.max(q.x), p.y.max(q.y)));
        let level = (q.y - p.y).abs() <= EPS;
        let upright = (q.x - p.x).abs() <= EPS;
        if !(p.is_ok() && q.is_ok()) || level == upright {
            skipped += 1;
            continue;
        }
        // A level leg lies on one `y`, an upright one on one `x`.
        let (a, b) = if level { (Point::new(a.x, p.y), Point::new(b.x, p.y)) } else { (Point::new(p.x, a.y), Point::new(p.x, b.y)) };
        out.push(Leg { wire: w.id, a, b, level, glued: w.glued });
    }
    (out, skipped)
}

/// The legs of a wire that are neither level nor upright, and within the limit.
fn slanted_legs(w: &Wire) -> Vec<(Point, Point)> {
    let slanted = |p: Point, q: Point| (q.x - p.x).abs() > EPS && (q.y - p.y).abs() > EPS;
    w.legs.iter().copied().filter(|&(p, q)| p.is_ok() && q.is_ok() && slanted(p, q)).collect()
}

/// The size of a bucket for these legs: as for boxes ([`cell_for`]), and no more than [`widest_bucket`] says.
fn bucket_size(legs: &[Option<Leg>]) -> f64 {
    let sides: Vec<f64> = legs.iter().flatten().map(|l| (l.b.x - l.a.x).max(l.b.y - l.a.y)).collect();
    let count = sides.len();
    let by_median = cell_for(sides);
    let Some(extent) = legs.iter().flatten().map(Leg::rect).reduce(|all, leg| all.union(&leg)) else { return by_median };
    by_median.min(widest_bucket(&extent, count)).max(1.0e-6)
}

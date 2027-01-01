//! The lanes of a pool. DiaCraft's pool has one level of them, so those that hold others give way to what is in them.

use std::sync::Arc;

use super::front::Front;
use super::given::GivenLane;
use super::ids::{Home, Named};
use super::part::Part;
use crate::error::Error;
use crate::limits::MAX_LANE_SET_DEPTH;
use crate::notes::{case, class};
use crate::raw::RawLane;

/// The lane round each lane of one pool.
struct Nesting {
    /// The place of the pool's first lane among those of the file.
    first: usize,
    round: Vec<Option<usize>>,
    /// How many steps from lane to lane were taken.
    steps: u64,
}

impl Nesting {
    fn round(&self, lane: usize) -> Option<usize> {
        self.round.get(lane.checked_sub(self.first)?).copied().flatten()
    }

    /// Whether `lane` is one of this pool's.
    fn holds(&self, lane: usize) -> bool {
        lane.checked_sub(self.first).is_some_and(|at| at < self.round.len())
    }

    /// Puts `inner` in `outer`, unless it is in a lane already or that would close a circle.
    fn put(&mut self, inner: usize, outer: usize) -> Result<(), Error> {
        if self.round(inner).is_some() || self.above(outer)?.contains(&inner) {
            return Ok(());
        }
        if let Some(round) = inner.checked_sub(self.first).and_then(|at| self.round.get_mut(at)) {
            *round = Some(outer);
        }
        Ok(())
    }

    /// `lane` and the lanes round it, the innermost first: no more than the limit.
    fn above(&mut self, lane: usize) -> Result<Vec<usize>, Error> {
        let mut above = vec![lane];
        let mut at = lane;
        while let Some(round) = self.round(at) {
            if above.len() >= MAX_LANE_SET_DEPTH {
                return Err(Error::too_large(format!("lanes are nested more than {MAX_LANE_SET_DEPTH} levels deep")));
            }
            self.steps = self.steps.saturating_add(1);
            above.push(round);
            at = round;
        }
        Ok(above)
    }
}

impl<'a> Front<'a> {
    /// Reads the lanes of the pool `part` at `pool`. → those that are drawn, as places in the list of the lanes.
    pub(super) fn lanes(&mut self, part: &Part<'a>, pool: usize, process: Option<usize>) -> Result<Vec<usize>, Error> {
        let lanes: Vec<&Part<'a>> = part.listed("Lanes", "Lane").collect();
        let first = self.given.lanes.len();
        for lane in &lanes {
            let at = self.given.lanes.len();
            let id = self.own(lane, Named::Lane, Home { process: Some(pool), set: None }, at);
            let entries = self.node_entries(lane, id, false);
            self.given.lanes.push(GivenLane { id, pool, drawn: None, entries });
            self.leaves.push(at);
            if let Some(pool) = self.given.pools.get_mut(pool) {
                pool.lanes.push(at);
            }
        }
        let mut nesting = self.nesting(&lanes, pool, first)?;
        let mut holds_lanes = vec![false; lanes.len()];
        for round in nesting.round.iter().flatten() {
            if let Some(holds) = round.checked_sub(first).and_then(|at| holds_lanes.get_mut(at)) {
                *holds = true;
            }
        }
        let mut drawn = Vec::new();
        let mut has_leaf = vec![false; lanes.len()];
        for ((at, lane), is_outer) in (first..).zip(&lanes).zip(holds_lanes) {
            let id = lane.word("Id").unwrap_or_default();
            let name = self.text(lane, "Name", id);
            let documentation = self.documentation(lane, id);
            if is_outer {
                self.raw.notes.add(class::LANE_NESTING_FLATTENED, if name.trim().is_empty() { id } else { &name });
                if !documentation.is_empty() {
                    self.raw.notes.add(class::NOT_CARRIED, &case(id, "Documentation"));
                }
                continue;
            }
            let place = self.raw.lanes.len();
            drawn.push(place);
            if let Some(lane) = self.given.lanes.get_mut(at) {
                lane.drawn = Some(place);
            }
            self.raw.lanes.push(RawLane {
                id,
                name,
                documentation,
                rows: Arc::default(),
                process: process.unwrap_or_default(),
                members: Vec::new(),
                is_left_out: false,
                settings: Vec::new(),
            });
            // The first lane inside one that holds others stands for it.
            for outer in nesting.above(at)?.into_iter().skip(1) {
                let Some(has) = outer.checked_sub(first).and_then(|at| has_leaf.get_mut(at)) else { continue };
                if !std::mem::replace(has, true)
                    && let Some(leaf) = self.leaves.get_mut(outer)
                {
                    *leaf = at;
                }
            }
        }
        self.steps = self.steps.saturating_add(nesting.steps);
        Ok(drawn)
    }

    /// Which lane is in which, by the outer one's word or by the inner one's.
    fn nesting(&mut self, lanes: &[&Part<'a>], pool: usize, first: usize) -> Result<Nesting, Error> {
        let mut nesting = Nesting { first, round: vec![None; lanes.len()], steps: 0 };
        let home = Home { process: Some(pool), set: None };
        let own = self.raw.participants.get(pool).map_or("", |pool| pool.id);
        for (at, lane) in (first..).zip(lanes) {
            let id = lane.word("Id").unwrap_or_default();
            // A lane may name its pool as what is round it.
            if let Some(named) = lane.word("ParentLane").filter(|named| *named != own) {
                match self.ids.near(Named::Lane, home, named).filter(|outer| nesting.holds(*outer)) {
                    Some(outer) => nesting.put(at, outer)?,
                    None => self.unresolved(id, "ParentLane"),
                }
            }
            for inner in lane.all("NestedLane") {
                match inner.word("LaneId").and_then(|named| self.ids.near(Named::Lane, home, named)).filter(|inner| nesting.holds(*inner)) {
                    Some(inner) => nesting.put(inner, at)?,
                    None => self.unresolved(id, "NestedLane"),
                }
            }
        }
        Ok(nesting)
    }
}

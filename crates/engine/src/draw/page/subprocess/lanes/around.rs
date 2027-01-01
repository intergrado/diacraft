//! What stays round the shapes that Create from Selection moves: the containers that hold them by their ties, and whose the lanes among those are.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::draw::Problem;
use crate::draw::container::{Band, Holders, Swimlanes};

/// The containers round the shapes that move, each read once however many shapes it holds.
pub(super) struct Around<'a, 'd> {
    holders: &'a Holders<'d>,
    /// The shapes that move: what one of them holds goes with it.
    going: &'a HashSet<u32>,
    /// What is met from each container that holds a shape that moves, itself first.
    met: HashMap<u32, Rc<Met>>,
    lists: HashMap<u32, Rc<Swimlanes>>,
}

/// What is met on the way out from a shape through the containers that stay, as far as the first part of a flowchart on each way.
#[derive(Default)]
pub(super) struct Met {
    /// The containers, each once.
    pub holders: Vec<u32>,
    /// Whose each lane among them is.
    pub lanes: Vec<Rc<Swimlanes>>,
}

impl<'a, 'd> Around<'a, 'd> {
    pub(super) fn new(holders: &'a Holders<'d>, going: &'a HashSet<u32>) -> Around<'a, 'd> {
        Around { holders, going, met: HashMap::new(), lists: HashMap::new() }
    }

    /// What is met from the shape `shape`, for each container that holds it and stays. **The work of the edit is charged for all that is given, read before or not**: many shapes in one container
    /// that stands in many others are as many looks at each of those.
    pub(super) fn of(&mut self, shape: u32) -> Result<Vec<Rc<Met>>, Problem> {
        let mut all = Vec::new();
        for holder in self.staying(shape)? {
            let met = self.met_from(holder)?;
            self.holders.charge(met.holders.len().saturating_add(met.lanes.len()))?;
            all.push(met);
        }
        Ok(all)
    }

    /// The containers that hold the shape `shape` and stay.
    fn staying(&self, shape: u32) -> Result<Vec<u32>, Problem> {
        Ok(self.holders.containers_of(shape)?.into_iter().filter(|holder| !self.going.contains(holder)).collect())
    }

    /// What is met from the container `first`.
    fn met_from(&mut self, first: u32) -> Result<Rc<Met>, Problem> {
        if let Some(known) = self.met.get(&first) {
            return Ok(Rc::clone(known));
        }
        let mut met = Met::default();
        let mut seen = HashSet::from([first]);
        let mut work = vec![first];
        while let Some(holder) = work.pop() {
            met.holders.push(holder);
            let lane = match self.holders.band(holder)? {
                Band::Beside => continue,
                Band::Lane(None) => Some(Rc::new(Swimlanes::Untold)),
                // A lane in a list that is no list of lanes has lost its flowchart.
                Band::Lane(Some(list)) => Some(match self.swimlanes(list)? {
                    lanes if *lanes == Swimlanes::Other => Rc::new(Swimlanes::Untold),
                    lanes => lanes,
                }),
                Band::Listed(list) => Some(self.swimlanes(list)?).filter(|lanes| **lanes == Swimlanes::Untold),
                Band::No => None,
            };
            match lane {
                Some(lanes) => met.lanes.push(lanes),
                None => work.extend(self.staying(holder)?.into_iter().filter(|next| seen.insert(*next))),
            }
        }
        let met = Rc::new(met);
        self.met.insert(first, Rc::clone(&met));
        Ok(met)
    }

    /// Whose the list `list` is.
    fn swimlanes(&mut self, list: u32) -> Result<Rc<Swimlanes>, Problem> {
        if let Some(known) = self.lists.get(&list) {
            return Ok(Rc::clone(known));
        }
        let read = Rc::new(self.holders.swimlanes(list)?);
        self.lists.insert(list, Rc::clone(&read));
        Ok(read)
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/page/subprocess/lanes/around/tests.rs"]
mod tests;

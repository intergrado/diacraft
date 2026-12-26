//! The containers and swimlanes of a page, and in which of them each shape stands.

use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;

use crate::draw::Problem;
use crate::draw::container::{describe, plain_list_items, swimlane};

/// The most containers above one that are looked through: a page of more is refused by the writer's own limit of 32 levels.
const MOST_ABOVE: usize = 64;

/// The lanes of one cross-functional flowchart.
pub(super) struct Swimlane {
    /// The shape that holds them. With none, they stand where the list of lanes does.
    pub(super) frame: Option<u32>,
    pub(super) list: u32,
    pub(super) lanes: Vec<u32>,
    pub(super) phases: Vec<u32>,
}

/// The shapes of a page that hold others, as the containers' own engine reads their ties.
#[derive(Default)]
pub(super) struct Ties {
    /// The containers, the frames of swimlanes and the lanes.
    pub(super) holding: HashSet<u32>,
    /// The frames of swimlanes and their lanes: subgraphs whatever they hold.
    pub(super) structures: HashSet<u32>,
    /// The lists of swimlanes and their phases, which are not written.
    pub(super) unwritten: HashSet<u32>,
    /// The items of the lists that are no lists of lanes or phases.
    pub(super) items: HashSet<u32>,
    pub(super) swimlanes: Vec<Swimlane>,
    pub(super) phases: Vec<u32>,
    /// The member that holds the words of a container's heading, when the container does not hold them itself.
    pub(super) titles: HashMap<u32, u32>,
    holders: HashMap<u32, Vec<u32>>,
}

impl Ties {
    /// The ties of the shapes `tops` of page `page`.
    pub(super) fn read(doc: &Document, page: u32, tops: &[u32]) -> Result<Ties, Problem> {
        let (containers, held) = describe(doc, page, tops)?;
        let mut ties = Ties { items: plain_list_items(doc, page)?, ..Ties::default() };
        for info in containers {
            ties.holding.insert(info.id);
            if info.text_shape != info.id {
                ties.titles.insert(info.id, info.text_shape);
            }
            ties.holders.insert(info.id, info.inside);
        }
        ties.holders.extend(held.into_iter().map(|(id, _, holders)| (id, holders)));
        for structure in swimlane::describe(doc, page)? {
            let lanes: Vec<u32> = structure.lanes.iter().map(|lane| lane.id).collect();
            ties.unwritten.extend(structure.phase_list.into_iter().chain([structure.lane_list]));
            let phases: Vec<u32> = structure.phases.iter().map(|phase| phase.id).collect();
            ties.phases.extend(phases.iter().copied());
            ties.structures.extend(structure.frame.into_iter().chain(lanes.iter().copied()));
            // A lane stands in its frame, whatever the ties name.
            for lane in &lanes {
                ties.holders.entry(*lane).or_default().extend(structure.frame);
            }
            ties.swimlanes.push(Swimlane { frame: structure.frame, list: structure.lane_list, lanes, phases });
        }
        ties.unwritten.extend(ties.phases.iter().copied());
        ties.holding.extend(ties.structures.iter().copied());
        ties.holding.retain(|id| !ties.unwritten.contains(id));
        Ok(ties)
    }

    /// The container that the shape `id` stands in, of those in `among`: the innermost of those that hold it, and of two that do not hold each other the one behind, the first by
    /// `place` in the drawing order.
    pub(super) fn holder(&self, id: u32, among: &HashSet<u32>, place: &HashMap<u32, usize>) -> Option<u32> {
        let holders: Vec<u32> = self.holders_of(id).iter().copied().filter(|holder| *holder != id && among.contains(holder)).collect();
        let outer: HashSet<u32> = if holders.len() > 1 { holders.iter().flat_map(|&holder| self.above(holder)).collect() } else { HashSet::new() };
        let behind = |held: &[u32]| held.iter().copied().min_by_key(|holder| place.get(holder).copied().unwrap_or(usize::MAX));
        let inner: Vec<u32> = holders.iter().copied().filter(|holder| !outer.contains(holder)).collect();
        behind(&inner).or_else(|| behind(&holders))
    }

    /// Where each shape stands among those beside it: its place in the drawing order, and for the lanes of a swimlane their order at the places their shapes take.
    pub(super) fn keys(&self, place: &HashMap<u32, usize>) -> HashMap<u32, (usize, usize)> {
        let mut keys: HashMap<u32, (usize, usize)> = place.iter().map(|(&id, &at)| (id, (at, 0))).collect();
        for swimlane in &self.swimlanes {
            let mut places: Vec<usize> = swimlane.lanes.iter().filter_map(|lane| place.get(lane).copied()).collect();
            places.sort_unstable();
            let list = place.get(&swimlane.list).copied();
            for (rank, lane) in swimlane.lanes.iter().enumerate() {
                let at = if swimlane.frame.is_some() { places.get(rank).copied() } else { list };
                if let Some(at) = at {
                    keys.insert(*lane, (at, rank));
                }
            }
        }
        keys
    }

    fn holders_of(&self, id: u32) -> &[u32] {
        self.holders.get(&id).map_or(&[], Vec::as_slice)
    }

    /// The containers that hold the shape `id`, and those that hold them, without `id` itself.
    pub(super) fn above(&self, id: u32) -> HashSet<u32> {
        let (mut found, mut open) = (HashSet::new(), vec![id]);
        while let Some(at) = open.pop() {
            for &holder in self.holders_of(at) {
                if holder != id && found.len() < MOST_ABOVE && found.insert(holder) {
                    open.push(holder);
                }
            }
        }
        found
    }
}

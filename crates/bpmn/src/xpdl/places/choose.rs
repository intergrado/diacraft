//! Which program's entries are used: those of the one that gives most elements a place.

use std::cmp::Reverse;
use std::collections::HashMap;

use super::board::Board;
use super::sizes::usual;
use super::spot::Spot;
use crate::notes::xpdl_class;
use crate::raw::Origin;
use crate::xpdl::given::{FlowEntry, NodeEntry};

/// Most different programs that are looked at. The rest are passed over.
const MAX_TOOLS: usize = 1_024;

/// How many elements each program gives a place, in the order the programs are met.
#[derive(Default)]
struct Tally<'a> {
    tools: Vec<Tool<'a>>,
    places: HashMap<Option<&'a str>, usize>,
    /// How many elements were looked at.
    elements: usize,
}

struct Tool<'a> {
    /// Its `ToolId`. `None` for the entries that have none.
    id: Option<&'a str>,
    count: usize,
    /// The number of the last element it was counted for, so that two entries of one element count once.
    last: usize,
}

impl<'a> Tally<'a> {
    /// Counts the element whose entries are `entries`.
    fn take(&mut self, entries: &[NodeEntry<'a>]) {
        self.elements = self.elements.saturating_add(1);
        for entry in entries {
            let at = match self.places.get(&entry.tool) {
                Some(at) => *at,
                None if entry.tool.is_none() || self.tools.len() < MAX_TOOLS => {
                    let at = self.tools.len();
                    self.tools.push(Tool { id: entry.tool, count: 0, last: 0 });
                    self.places.insert(entry.tool, at);
                    at
                }
                None => continue,
            };
            let Some(tool) = self.tools.get_mut(at) else { continue };
            if entry.point.is_some() && tool.last != self.elements {
                tool.last = self.elements;
                tool.count = tool.count.saturating_add(1);
            }
        }
    }

    /// The program that places most elements: of those that place as many, none, then the first.
    fn winner(&self) -> Option<&'a str> {
        let most = self.tools.iter().enumerate().max_by_key(|(at, tool)| (tool.count, tool.id.is_none(), Reverse(*at)));
        most.and_then(|(_, tool)| tool.id)
    }
}

/// Finds the program whose entries are used, and what it says of each pool, lane and shape.
pub(super) fn choose(board: &mut Board<'_, '_>) {
    let given = board.given;
    let mut tally = Tally::default();
    for pool in &given.pools {
        tally.take(&pool.entries);
        pool.lanes.iter().filter_map(|lane| given.lanes.get(*lane)).for_each(|lane| tally.take(&lane.entries));
    }
    for (node, _) in given.nodes.iter().zip(&board.raw.nodes).filter(|(_, raw)| raw.origin != Origin::DataStore) {
        tally.take(&node.entries);
    }
    let tool = tally.winner();
    // Without a place in the file no program is preferred to another.
    if tally.tools.iter().any(|tool| tool.count > 0) {
        for id in tally.tools.iter().filter(|other| other.id != tool).filter_map(|other| other.id) {
            board.raw.notes.add(xpdl_class::TOOLS_LEFT_OUT, id);
        }
    }
    let units = board.units;
    board.tool = tool;
    board.pools = given.pools.iter().map(|pool| Spot::new(node_entry(&pool.entries, tool), (0.0, 0.0))).collect();
    board.lanes = given.lanes.iter().map(|lane| Spot::new(node_entry(&lane.entries, tool), (0.0, 0.0))).collect();
    let nodes = given.nodes.iter().zip(&board.raw.nodes).map(|(node, raw)| {
        let (width, height) = usual(&raw.kind);
        Spot::new(node_entry(&node.entries, tool), (width * units, height * units))
    });
    board.nodes = nodes.collect();
}

/// The entry of a pool, a lane or a shape that is used when the program is `tool`: its first, else the first of no program.
fn node_entry<'a>(entries: &[NodeEntry<'a>], tool: Option<&str>) -> Option<NodeEntry<'a>> {
    let of = |tool: Option<&str>| entries.iter().find(|entry| entry.tool == tool);
    of(tool).or_else(|| of(None)).copied()
}

/// The entry of a connector that is used when the program is `tool`.
pub(super) fn flow_entry<'e, 'a>(entries: &'e [FlowEntry<'a>], tool: Option<&str>) -> Option<&'e FlowEntry<'a>> {
    let of = |tool: Option<&str>| entries.iter().find(|entry| entry.tool == tool);
    of(tool).or_else(|| of(None))
}

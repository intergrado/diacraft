//! The pools of a page and their lanes.

use std::collections::HashMap;

use diacraft_doc::SheetRef;

use super::holding::Holding;
use super::name::name_of;
use super::rows::Rows;
use crate::draw::{Problem, Reader};

/// The frame of a BPMN pool, or of a cross-functional flowchart round BPMN elements.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pool {
    /// The `ID` of the frame.
    pub(crate) shape: u32,
    pub(crate) name: String,
    /// Its lanes in the order of their list, in `ProcessGraph::lanes`.
    pub(crate) lanes: Vec<usize>,
}

/// A lane of a pool, or one with an element in it that no pool lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Lane {
    /// The `ID` of the shape.
    pub(crate) shape: u32,
    pub(crate) name: String,
}

/// The pools and the lanes of a page, and where each is by the `ID` of its shape.
#[derive(Clone, Debug, Default)]
pub(super) struct Pools {
    pub(super) pools: Vec<Pool>,
    pub(super) lanes: Vec<Lane>,
    pool_at: HashMap<u32, usize>,
    lane_at: HashMap<u32, usize>,
}

impl Pools {
    /// The pools whose frames are `frames`, in the order of the page, and their lanes; then the lanes among `lanes` that no pool lists.
    pub(super) fn read(reader: &Reader<'_>, holding: &mut Holding<'_, '_>, mut frames: Vec<u32>, lanes: &[u32]) -> Result<Pools, Problem> {
        frames.sort_by_key(|id| holding.place(*id));
        frames.dedup();
        let mut found = Pools::default();
        for shape in frames {
            let of_frame = holding.lanes_of(shape)?;
            let lanes = of_frame.into_iter().map(|lane| found.lane(reader, holding, lane)).collect();
            found.pool_at.insert(shape, found.pools.len());
            found.pools.push(Pool { shape, name: name_at(reader, holding, shape), lanes });
        }
        for lane in lanes {
            found.lane(reader, holding, *lane);
        }
        Ok(found)
    }

    /// The place of the pool whose frame is `shape`.
    pub(super) fn pool_of(&self, shape: u32) -> Option<usize> {
        self.pool_at.get(&shape).copied()
    }

    /// The place of the lane that is `shape`.
    pub(super) fn lane_of(&self, shape: u32) -> Option<usize> {
        self.lane_at.get(&shape).copied()
    }

    /// The place of the lane that is `shape`, listed when it is not yet.
    fn lane(&mut self, reader: &Reader<'_>, holding: &Holding<'_, '_>, shape: u32) -> usize {
        if let Some(known) = self.lane_of(shape) {
            return known;
        }
        let at = self.lanes.len();
        self.lane_at.insert(shape, at);
        self.lanes.push(Lane { shape, name: name_at(reader, holding, shape) });
        at
    }
}

fn name_at(reader: &Reader<'_>, holding: &Holding<'_, '_>, id: u32) -> String {
    let Some(sheet) = holding.sheet(id) else { return String::new() };
    let SheetRef::Shape(at) = &sheet else { return String::new() };
    name_of(reader, at, &Rows::new(reader, &sheet))
}

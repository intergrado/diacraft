//! A cross-functional flowchart's own shapes, and whose a list of lanes is.

use super::Holders;
use crate::draw::Problem;
use crate::draw::container::{is_pool_frame, lists};

/// The shapes of a cross-functional flowchart itself, by their `ID`s: what it is without the shapes that stand in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Flowchart {
    /// `None` for a list of lanes that no frame holds, as a file may have one.
    pub frame: Option<u32>,
    pub lane_list: u32,
    /// The lanes and the phases, each in the order of its list.
    pub lanes: Vec<u32>,
    pub phase_list: Option<u32>,
    pub phases: Vec<u32>,
}

/// Whose a list is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Swimlanes {
    /// The lanes of a cross-functional flowchart, DiaCraft's own or one that a file's cells tell.
    Flowchart(Flowchart),
    /// The lanes of a BPMN pool.
    Pool,
    /// Lanes or phases of a file, which its cells do not tell apart: two lists that no name tells, or more members than are read as lanes.
    Untold,
    /// Neither lanes nor phases.
    Other,
}

impl Flowchart {
    /// Its shapes: the frame, the lists, the lanes and the phases.
    pub(crate) fn parts(&self) -> impl Iterator<Item = u32> + '_ {
        let lists = self.frame.into_iter().chain([self.lane_list]).chain(self.phase_list);
        lists.chain(self.lanes.iter().copied()).chain(self.phases.iter().copied())
    }

    /// The shape that stands for all of it: the frame, or the list of lanes that no frame holds.
    pub(crate) fn head(&self) -> u32 {
        self.frame.unwrap_or(self.lane_list)
    }

    /// Whose the list `list` of the page is.
    pub(super) fn read(holders: &Holders<'_>, list: u32) -> Result<Swimlanes, Problem> {
        let page = &holders.0;
        let Some(structure) = lists::structure_of(page, list)? else {
            return Ok(if is_untold(holders, list)? { Swimlanes::Untold } else { Swimlanes::Other });
        };
        if let Some(frame) = structure.frame
            && is_pool_frame(page, frame)?
        {
            return Ok(Swimlanes::Pool);
        }
        Ok(Swimlanes::Flowchart(Flowchart {
            frame: structure.frame,
            lane_list: structure.lanes,
            lanes: page.list_members_of(structure.lanes)?,
            phase_list: structure.phases,
            phases: structure.phases.map(|phases| page.list_members_of(phases)).transpose()?.unwrap_or_default(),
        }))
    }
}

/// Whether the list `list`, which is no part of a structure that is read, holds what may be the lanes or the phases of one: it has no row of DiaCraft's that says otherwise, and each shape it holds
/// is typed `Container`.
fn is_untold(holders: &Holders<'_>, list: u32) -> Result<bool, Problem> {
    let page = &holders.0;
    if page.typed(list) != Some("List") || lists::own_role(page, list)?.is_some() {
        return Ok(false);
    }
    let held = page.list_members_of(list)?;
    // More than the most that is read as lanes says enough, however many more there are.
    let asked = held.iter().take(lists::MAX_LIST_MEMBERS.saturating_add(1));
    Ok(!held.is_empty() && asked.into_iter().all(|member| page.typed(*member) == Some("Container")))
}

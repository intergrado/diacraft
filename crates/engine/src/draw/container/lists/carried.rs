//! What stands in a phase that moved along the lanes goes with it (ours: a step stays in its phase).

use std::collections::HashSet;

use super::super::glued_at_both_ends;
use super::super::page::Page;
use super::phase_spans::{Span, phase_at};
use super::{Dir, EPS, MAX_LIST_MEMBERS, Screen, Structure};
use crate::draw::Problem;

/// The phases of a structure whose lanes lie `dir`, as an edit found them and as it leaves them, along the lanes and seen in a mirror for one that runs from right to left (`mirror`).
pub(super) struct Shifted<'a> {
    pub(super) dir: Dir,
    pub(super) mirror: bool,
    /// The span each phase had before the edit.
    pub(super) stood: &'a [Span],
    /// How far each phase moved.
    pub(super) shifts: &'a [f64],
}

/// A distance on the page, y up.
type Vector = (f64, f64);

impl Shifted<'_> {
    /// How far on the page a shape with the box `b` goes with the phase that its middle lies in: nothing before the first phase, and in one that did not move.
    fn of(&self, b: Screen) -> Vector {
        let seen = if self.mirror { b.mirrored() } else { b };
        let by = phase_at(self.stood, seen.middle(self.dir.turned())).and_then(|n| self.shifts.get(n)).copied().unwrap_or(0.0);
        match self.dir {
            Dir::Down if self.mirror => (-by, 0.0),
            Dir::Down => (by, 0.0),
            // Standing lanes run down the page, whose own axis runs up.
            Dir::Across => (0.0, -by),
        }
    }
}

/// The moves of the shapes that the lanes of `s` hold themselves and that stand in a phase that moved, each by its phase's shift and by the move that `moves` has for its lane. **By the place, not
/// by a tie**, so it holds for another program's drawing too, and each once, though the list of lanes and the phase name it as well. A shape that only these name, one put in a lane that takes none,
/// goes with its phase alone. What a container among them holds goes with that container, and the parts of the structure are laid out and never carried. The reads are charged.
pub(super) fn carried(page: &Page<'_>, s: &Structure, phases: &Shifted<'_>, moves: &[(u32, Vector)]) -> Result<Vec<(u32, Vector)>, Problem> {
    if phases.shifts.iter().all(|by| by.abs() <= EPS) {
        return Ok(Vec::new());
    }
    let lanes = page.list_members_of(s.lanes)?;
    let mut skip: HashSet<u32> = s.frame.into_iter().chain([s.lanes]).chain(s.phases).chain(lanes.iter().copied()).collect();
    let phase_ids = match s.phases {
        Some(list) => page.list_members_of(list)?,
        None => Vec::new(),
    };
    skip.extend(phase_ids.iter().copied());
    // A connector's glued ends go with the shapes they are glued to.
    skip.extend(glued_at_both_ends(page.doc, page.id));
    let mut out = Vec::new();
    // The lanes first, so that a shape goes with its lane.
    for holder in lanes.iter().take(MAX_LIST_MEMBERS).chain([&s.lanes]).chain(phase_ids.iter().take(MAX_LIST_MEMBERS)) {
        let held = page.members_of(*holder)?;
        skip.extend(inside_of(page, &held)?);
        let with = moves.iter().find(|(id, _)| id == holder).map_or((0.0, 0.0), |(_, by)| *by);
        for id in held {
            page.work.charge(1)?;
            if !skip.insert(id) {
                continue;
            }
            let Some(b) = page.bounds(id)?.map(Screen::of) else { continue };
            let by = phases.of(b);
            if by.0.abs() > EPS || by.1.abs() > EPS {
                out.push((id, (with.0 + by.0, with.1 + by.1)));
            }
        }
    }
    Ok(out)
}

/// The shapes that the containers among `held` hold, at any depth.
fn inside_of(page: &Page<'_>, held: &[u32]) -> Result<HashSet<u32>, Problem> {
    let mut inner = HashSet::new();
    for id in held {
        if page.is_container(*id) {
            inner.extend(page.contents(&[*id])?);
        }
    }
    Ok(inner)
}

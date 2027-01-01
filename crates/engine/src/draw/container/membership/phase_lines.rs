//! The phases of a structure as they lie along its lanes, and which of them holds a shape.

use super::super::lists::phase_spans::{Span, phase_at};
use super::super::lists::{Dir, MAX_LIST_MEMBERS, Screen, Structure, direction, right_to_left};
use super::super::page::{Page, Rect};
use crate::draw::Problem;

/// Lines that lie nearer to each other than this, in drawing units, are where they were.
const SAME: f64 = 1.0e-9;

/// The phases of a structure as they lie along its lanes, seen in a mirror for one that runs from right to left.
pub(in crate::draw::container) struct PhaseLines {
    dir: Dir,
    mirror: bool,
    /// The phases that have a box, in the order of their list.
    phases: Vec<u32>,
    /// Where each of them lies, in the same order.
    spans: Vec<Span>,
}

impl PhaseLines {
    /// The phases of the structure `s` as they lie on the page; `None` for a structure with no phase that has a box. The reads are charged.
    pub(super) fn read(page: &Page<'_>, s: &Structure) -> Result<Option<PhaseLines>, Problem> {
        let (Some(list), Some(dir)) = (s.phases, direction(page, s.lanes)?) else { return Ok(None) };
        let mut lines = PhaseLines { dir, mirror: right_to_left(page, s, dir)?, phases: Vec::new(), spans: Vec::new() };
        for phase in page.list_members_of(list)?.into_iter().take(MAX_LIST_MEMBERS) {
            page.work.charge(2)?;
            let Some(b) = page.bounds(phase)? else { continue };
            let (near, far) = lines.along(b);
            lines.phases.push(phase);
            lines.spans.push(Span { near, far });
        }
        Ok((!lines.phases.is_empty()).then_some(lines))
    }

    /// Where the box `b` begins and ends along the lanes.
    fn along(&self, b: Rect) -> (f64, f64) {
        let b = Screen::of(b);
        let b = if self.mirror { b.mirrored() } else { b };
        match self.dir {
            Dir::Down => (b.l, b.r),
            Dir::Across => (b.t, b.b),
        }
    }

    /// The phase that holds a shape with the box `b`: the one its middle lies in, on a line the later one, and none before the first phase, where the lanes' titles are ([`phase_at`]).
    pub(super) fn phase_of(&self, b: Rect) -> Option<u32> {
        let (near, far) = self.along(b);
        phase_at(&self.spans, near.midpoint(far)).and_then(|n| self.phases.get(n)).copied()
    }

    /// Whether the shape `id` is one of the phases.
    pub(super) fn holds(&self, id: u32) -> bool {
        self.phases.contains(&id)
    }

    /// Whether the phases are the ones of `other`, each beginning where it begins there: no line between two of them moved.
    pub(super) fn begin_as(&self, other: &PhaseLines) -> bool {
        self.phases == other.phases && self.spans.iter().zip(&other.spans).all(|(a, b)| (a.near - b.near).abs() <= SAME)
    }
}

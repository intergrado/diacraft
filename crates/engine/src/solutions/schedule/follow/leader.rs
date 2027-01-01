//! What other shapes go along with: a timeline or the frame of a Gantt chart.

use std::collections::HashMap;

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::lie::Lie;
use super::mark::dates_of;
use super::moved::Moved;
use super::stand::{Stand, apart, same_way};
use crate::draw::Reader;
use crate::schedule::timeline::Role;
use crate::stencil;

/// What other shapes go along with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Leader {
    /// A timeline, with the marks, the milestones and the intervals on it.
    Timeline,
    /// The frame of a Gantt chart, with the parts of the chart.
    Frame,
}

impl Leader {
    /// The document's masters that are timelines or chart frames, by their `ID`: empty for a drawing with none. No shape of a page is read.
    pub(super) fn masters(doc: &Document) -> HashMap<u32, Leader> {
        doc.masters.iter().filter_map(|master| Some((master.id, Leader::of(stencil::known_master(master)?.1.id)?))).collect()
    }

    fn of(master: &str) -> Option<Leader> {
        if master == "gantt.gantt-chart-frame" {
            return Some(Leader::Frame);
        }
        Role::of(master).filter(|role| role.is_timeline()).map(|_| Leader::Timeline)
    }

    /// The `User` row by which a shape says that it belongs to this one.
    pub(super) fn row(self) -> &'static str {
        match self {
            Leader::Timeline => "Timeline",
            Leader::Frame => "GanttChart",
        }
    }

    /// How the edit moved the leader; `None` when nothing goes along: a timeline whose ends are where they were or that has no length, a frame that stayed, and one of another size or turn. `near` is
    /// how far apart two places are that count as one.
    pub(super) fn moved(self, (old, was): (&Reader<'_>, &ShapeRef), (new, is): (&Reader<'_>, &ShapeRef), near: f64) -> Option<Moved> {
        match self {
            Leader::Timeline => {
                let (lay, lies) = (Lie::read(old, was)?, Lie::read(new, is)?);
                (!lay.is_same(&lies, near)).then(|| Moved::Timeline { was: lay, is: lies, dates: dates_of(new, &SheetRef::Shape(is.clone())) })
            }
            Leader::Frame => {
                let (was, is) = (Stand::read(old, was), Stand::read(new, is));
                let is_whole = !apart(was.size, is.size, near) && same_way(was.way, is.way);
                (is_whole && apart(was.pin, is.pin, near)).then_some(Moved::Frame((is.pin.0 - was.pin.0, is.pin.1 - was.pin.1)))
            }
        }
    }
}

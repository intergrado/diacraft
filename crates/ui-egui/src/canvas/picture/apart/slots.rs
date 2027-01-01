//! The pages in parts that a view has asked for.

use super::{Purpose, Slot};
use crate::canvas::picture::Plan;

/// The pages in parts that a view has asked for, one for each [`Purpose`].
#[derive(Default)]
pub(in crate::canvas::picture) struct Slots {
    glide: Slot,
    drag: Slot,
}

impl Slots {
    pub(super) fn of(&self, purpose: Purpose) -> &Slot {
        match purpose {
            Purpose::Glide => &self.glide,
            Purpose::Drag => &self.drag,
        }
    }

    pub(super) fn of_mut(&mut self, purpose: Purpose) -> &mut Slot {
        match purpose {
            Purpose::Glide => &mut self.glide,
            Purpose::Drag => &mut self.drag,
        }
    }

    /// Whether any is on its way.
    pub(in crate::canvas::picture) fn awaits(&self) -> bool {
        [&self.glide, &self.drag].into_iter().any(|slot| matches!(slot, Slot::Awaited(..)))
    }

    /// The one that waits for the answer `serial`, with the plan it was asked for by.
    pub(super) fn waiting_for(&mut self, serial: u64) -> Option<(&mut Slot, Plan)> {
        [&mut self.glide, &mut self.drag].into_iter().find_map(|slot| match slot {
            Slot::Awaited(awaited, plan) if *awaited == serial => {
                let plan = *plan;
                Some((slot, plan))
            }
            _ => None,
        })
    }
}

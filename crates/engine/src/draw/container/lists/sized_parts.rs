//! What one resize changed in a structure of lanes and phases.

use super::{Structure, Trigger};

/// What one resize changed in a structure of lanes and phases.
pub(super) struct SizedParts {
    pub(super) structure: Structure,
    /// Whether a lane was sized.
    pub(super) lane: bool,
    /// The length the list of lanes or the frame gives the lanes.
    pub(super) length: Option<f64>,
    /// The phases sized, the first one named first.
    pub(super) phases: Vec<u32>,
}

impl SizedParts {
    /// Adds what another shape of the same structure changed.
    pub(super) fn join(&mut self, mut next: SizedParts) {
        self.lane |= next.lane;
        self.length = self.length.or(next.length);
        self.phases.append(&mut next.phases);
    }

    /// The phase whose size the structure is laid out for: the first one named. **Lanes and phases sized together** (a flowchart stretched whole) are laid out from the boxes they have, every line
    /// where it was put, so none decides there.
    pub(super) fn phase(&self) -> Option<u32> {
        self.phases.first().copied().filter(|_| !self.lane)
    }

    /// The phases that were sized beside the one that decides, which are to have the boxes they had.
    pub(super) fn others(&self) -> &[u32] {
        if self.lane { &[] } else { self.phases.get(1..).unwrap_or(&[]) }
    }

    /// What the structure is laid out for; `width` is the width asked of the phase that decides, where one was.
    pub(super) fn trigger(&self, width: Option<f64>) -> Trigger {
        match (self.phase(), self.length.filter(|_| self.phases.is_empty())) {
            (Some(id), _) => Trigger::Phase { id, width },
            (None, Some(length)) => Trigger::Length(length),
            (None, None) => Trigger::Lanes,
        }
    }
}

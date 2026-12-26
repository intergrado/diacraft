//! The walk over the activities that lead to a page: which activity holds which sheet, and how deep the sub-processes lie.

use diacraft_bpmn::MAX_SUB_PROCESS_DEPTH;

use super::{Place, Tie};

/// The walk while it goes.
pub(super) struct Walk {
    /// The activity that holds each sheet: its sheet and its tie there.
    pub(super) holder: Vec<Option<(usize, Tie)>>,
    /// How many sub-processes each sheet holds one in another, those of the sheets inside it too.
    pub(super) tall: Vec<usize>,
}

impl Walk {
    /// Puts the sheet `to` in the activity of `tie`, which is on the sheet `sheet`, when no other holds it, it does not hold that activity itself and the sub-processes do not get too deep.
    pub(super) fn hold(&mut self, sheet: usize, tie: Tie, to: usize) {
        let below = self.tall.get(to).copied().unwrap_or(0);
        let is_free = self.holder.get(to).is_some_and(Option::is_none);
        if !(is_free && self.is_above(sheet, to, tie.level.saturating_add(below))) {
            return;
        }
        if let Some(holder) = self.holder.get_mut(to) {
            *holder = Some((sheet, tie));
        }
        let (mut at, mut tall) = (sheet, tie.level.saturating_add(below));
        for _ in 0..=MAX_SUB_PROCESS_DEPTH {
            let Some(own) = self.tall.get_mut(at).filter(|own| **own < tall) else { return };
            *own = tall;
            let Some((above, by)) = self.holder.get(at).copied().flatten() else { return };
            (at, tall) = (above, tall.saturating_add(by.level));
        }
    }

    /// Whether the way up from the sheet `from` does not meet the sheet `to`, and no more sub-processes lie one in another than a file may hold when `tall` of them are put on `from`.
    fn is_above(&self, from: usize, to: usize, tall: usize) -> bool {
        let (mut at, mut tall) = (from, tall);
        // Each step is one sub-process at least.
        for _ in 0..=MAX_SUB_PROCESS_DEPTH {
            if at == to || tall > MAX_SUB_PROCESS_DEPTH {
                return false;
            }
            let Some((above, by)) = self.holder.get(at).copied().flatten() else { return true };
            (at, tall) = (above, tall.saturating_add(by.level.max(1)));
        }
        false
    }

    /// What the sheet `at` is, when `is_written` says that the file has it.
    pub(super) fn place(&self, at: usize, is_written: bool) -> Place {
        let Some((sheet, tie)) = self.holder.get(at).copied().flatten() else {
            return if is_written { Place::Own } else { Place::LeftOut };
        };
        let (mut above, mut depth) = (sheet, 1_usize);
        for _ in 0..MAX_SUB_PROCESS_DEPTH {
            let Some((next, _)) = self.holder.get(above).copied().flatten() else { break };
            (above, depth) = (next, depth.saturating_add(1));
        }
        Place::Inside { sheet, element: tie.element, depth }
    }
}

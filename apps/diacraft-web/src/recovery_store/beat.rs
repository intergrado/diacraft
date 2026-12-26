//! The times beside this page's copies, written anew in a browser that has no locks.

use super::{Desk, Look, Progress};
use crate::browser_store::Step;

/// Writes the time beside each copy of this page anew, so that the other pages of a browser that has no locks know it is held. A copy that is in the database no more gets none.
pub(super) struct Beat {
    look: Look,
}

impl Beat {
    pub(super) fn begin(desk: &Desk<'_>) -> Beat {
        Beat { look: Look::begin(desk) }
    }

    pub(super) fn step(&mut self, desk: &mut Desk<'_>) -> Progress {
        let Some(looked) = self.look.answer(desk) else { return Progress::Waits };
        let now = desk.page.now();
        let there = looked.unwrap_or_default();
        let steps: Vec<Step> =
            desk.own.iter().filter(|(id, _)| there.iter().any(|copy| copy.id == **id)).map(|(id, own)| own.stored(id, now).put_details()).collect();
        if !steps.is_empty() {
            // The next beat comes in a minute, whatever the answer to this one is.
            drop(desk.database.change(steps));
        }
        Progress::Over
    }
}

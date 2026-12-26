//! The locks of a page that the browser had put aside and shows again.

use std::sync::mpsc::Receiver;

use super::ids::new_id;
use super::{Desk, Progress, poll};

/// The locks of a page that the browser had put aside, for its Back button, and shows again. A copy that another page has taken meanwhile is that page's: what this one writes next goes to a copy of
/// its own.
pub(super) struct Again {
    lost: Receiver<Vec<String>>,
}

impl Again {
    pub(super) fn begin(desk: &Desk<'_>) -> Again {
        Again { lost: desk.page.claim_again(desk.own.keys().cloned().collect()) }
    }

    pub(super) fn step(&self, desk: &mut Desk<'_>) -> Progress {
        let Some(lost) = poll(&self.lost, Vec::new) else { return Progress::Waits };
        for id in lost {
            if desk.own.remove(&id).is_none() {
                continue;
            }
            let own = new_id(desk.page.now(), desk.page.random());
            // The window knows the copy by the id it had first.
            let known = desk.renamed.iter().find(|(_, now)| **now == id).map(|(first, _)| first.clone());
            desk.renamed.insert(known.unwrap_or(id), own);
        }
        desk.show_newest();
        Progress::Over
    }
}

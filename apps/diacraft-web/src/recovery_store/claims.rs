//! The locks of several copies, asked for together.

use std::sync::mpsc::Receiver;

use super::{Desk, poll};

/// The locks of several copies that are to be taken away, asked for together: a copy that another page has opened since the look stays.
pub(super) struct Claims {
    asked: Vec<(String, Receiver<bool>)>,
    /// The ids this page holds by now.
    pub(super) granted: Vec<String>,
    /// The ids that another page holds.
    pub(super) refused: Vec<String>,
}

impl Claims {
    pub(super) fn ask(desk: &Desk<'_>, ids: &[String]) -> Claims {
        let asked = ids.iter().map(|id| (id.clone(), desk.page.claim(id))).collect();
        Claims { asked, granted: Vec::new(), refused: Vec::new() }
    }

    /// Whether every answer has come.
    pub(super) fn are_answered(&mut self) -> bool {
        for (id, answer) in std::mem::take(&mut self.asked) {
            match poll(&answer, || false) {
                Some(true) => self.granted.push(id),
                Some(false) => self.refused.push(id),
                None => self.asked.push((id, answer)),
            }
        }
        self.asked.is_empty()
    }

    /// Lets go of every lock, those too whose answer is still to come.
    pub(super) fn release(&self, desk: &Desk<'_>) {
        desk.release_all(&self.granted);
        self.asked.iter().for_each(|(id, _)| desk.page.release(id));
    }
}

//! The list of the copies that no living page holds.

use std::sync::mpsc::Sender;

use diacraft_ui_egui::{Kept, StoreRefusal};

use super::limits::is_old;
use super::{Desk, Job, Look, Progress, Removal, StoredCopy, send, words_of};

/// The list for the window. A copy that is too old, or is not to be offered again, is left out of it and is taken away.
pub(super) struct ListJob {
    look: Look,
    answer: Sender<Result<Vec<Kept>, String>>,
}

impl ListJob {
    pub(super) fn begin(desk: &Desk<'_>, answer: Sender<Result<Vec<Kept>, String>>) -> ListJob {
        ListJob { look: Look::begin(desk), answer }
    }

    pub(super) fn step(&mut self, desk: &mut Desk<'_>) -> Progress {
        let Some(looked) = self.look.answer(desk) else { return Progress::Waits };
        let listed = match looked {
            Ok(copies) => Ok(offered(copies, desk)),
            // A browser that keeps nothing for the page has no copies: that is said when one is written.
            Err(StoreRefusal::Forbidden) => Ok(Vec::new()),
            Err(refusal) => Err(words_of(refusal)),
        };
        send(&self.answer, listed);
        Progress::Over
    }
}

/// The copies of the list. Those that go are on their way out from now on.
fn offered(copies: Vec<StoredCopy>, desk: &mut Desk<'_>) -> Vec<Kept> {
    // An id whose copy is in the database no more has nothing left to say.
    let done: Vec<String> = desk.gone.ids().into_iter().filter(|id| !copies.iter().any(|copy| copy.id == *id)).collect();
    if !done.is_empty() {
        desk.gone.forget(&done);
    }
    let now = desk.page.now();
    let (going, kept): (Vec<StoredCopy>, Vec<StoredCopy>) =
        copies.into_iter().filter(|copy| !copy.held).partition(|copy| copy.gone || is_old(copy.written, now));
    if !going.is_empty() {
        let sweep = Removal::sweep(desk, &going.into_iter().map(|copy| copy.id).collect::<Vec<_>>());
        desk.begun.push(Job::Remove(sweep));
    }
    kept.into_iter().map(StoredCopy::into_kept).collect()
}

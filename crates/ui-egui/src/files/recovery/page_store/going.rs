//! A copy that the page's store was asked to take away.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use super::answer_of;
use crate::files::recovery::Finished;

/// A copy that the page's store was asked to take away.
pub(super) struct Going {
    id: String,
    /// Whether the list has its row, which goes with it. A copy of a drawing of this window has none.
    listed: bool,
    answer: Receiver<Result<(), String>>,
}

impl Going {
    /// The copy `id` of the list.
    pub(super) fn listed(id: &str, answer: Receiver<Result<(), String>>) -> Going {
        Going { id: id.to_owned(), listed: true, answer }
    }

    /// The copy `id` of a drawing of this window.
    pub(super) fn own(id: &str, answer: Receiver<Result<(), String>>) -> Going {
        Going { id: id.to_owned(), listed: false, answer }
    }

    pub(super) fn is_listed(&self) -> bool {
        self.listed
    }

    /// What the window does with the answer, or the copy that is still on its way. One of a drawing of this window is offered no more, whether it could be taken away or not: a failure is for the
    /// log.
    pub(super) fn answer(self) -> Result<Option<Finished>, Going> {
        let Some(result) = answer_of(&self.answer, Err) else { return Err(self) };
        if self.listed {
            return Ok(Some(Finished::Discard { path: PathBuf::from(self.id), result }));
        }
        if let Err(why) = result {
            log::warn!("a recovery copy that is offered no more could not be taken away: {why}");
        }
        Ok(None)
    }
}

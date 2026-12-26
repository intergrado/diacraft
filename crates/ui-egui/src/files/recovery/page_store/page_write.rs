//! A copy on its way into the page's store.

use diacraft_engine::guard::catch_panic;
use diacraft_engine::recovery::{Capture, Version};

use super::answer_of;
use super::ended::Ended;
use super::step::Step;
use crate::files::recovery::store::Record;
use crate::files::recovery::to_keep::ToKeep;
use crate::host::recovery_host::{Kept, RecoveryStore};
use crate::host::store_refusal::StoreRefusal;

/// A copy on its way into the page's store. It holds the drawing and not the bytes, which are made again for a second try.
pub(super) struct PageWrite {
    /// The id of the copy.
    pub(super) id: String,
    /// The version of the drawing, and of its master windows, that is written.
    pub(super) version: Version,
    /// The drawing's name, for what is said of the copy.
    pub(super) title: String,
    info: String,
    capture: Capture,
    /// A store that was full has been given room once.
    made_room: bool,
    step: Step,
}

impl PageWrite {
    /// Makes the bytes of the copy `id` of `keep` and hands them to `store`. The `Err` says why there are none: the drawing is too large.
    pub(super) fn start(store: &dyn RecoveryStore, id: String, mut keep: ToKeep) -> Result<PageWrite, String> {
        let masters = catch_panic(|| keep.capture.take_in_windows())?;
        let info = keep.page_info(&masters);
        let step = written(store, &id, &info, &keep.capture)?;
        let version = keep.capture.version().clone();
        Ok(PageWrite { id, version, title: keep.title, info, capture: keep.capture, made_room: false, step })
    }

    /// Hands the copy to `store` once more, after room was made.
    pub(super) fn again(&mut self, store: &dyn RecoveryStore) -> Result<(), String> {
        self.step = written(store, &self.id, &self.info, &self.capture)?;
        Ok(())
    }

    /// Goes on when `store` has answered. → what became of the write, none while an answer is still to come.
    pub(super) fn advance(&mut self, store: &dyn RecoveryStore) -> Option<Ended> {
        let full = Some(Ended::Answered(Err(StoreRefusal::Full)));
        match &self.step {
            Step::Writing(answer) => match answer_of(answer, |why| Err(StoreRefusal::Failed(why)))? {
                Err(StoreRefusal::Full) if !self.made_room => {
                    self.made_room = true;
                    self.step = Step::Listing(store.list());
                    None
                }
                answered => Some(Ended::Answered(answered)),
            },
            Step::Listing(answer) => match answer_of(answer, Err)?.ok().and_then(oldest) {
                Some(id) => {
                    let answer = store.discard(&id);
                    self.step = Step::Clearing { id, answer };
                    None
                }
                None => full,
            },
            Step::Clearing { id, answer } => match answer_of(answer, Err)? {
                Ok(()) => Some(Ended::MadeRoom(id.clone())),
                Err(_) => full,
            },
        }
    }
}

/// Makes the bytes of `capture` and hands them to `store`.
fn written(store: &dyn RecoveryStore, id: &str, info: &str, capture: &Capture) -> Result<Step, String> {
    let bytes = catch_panic(|| capture.to_bytes()).unwrap_or_else(Err)?;
    Ok(Step::Writing(store.write(id, info, bytes)))
}

/// The id of the oldest copy of `kept`. One whose details cannot be read goes before the others: nobody can tell what it is.
fn oldest(kept: Vec<Kept>) -> Option<String> {
    kept.into_iter().map(Record::of_page).min_by_key(Record::saved_at).map(|record| record.page_id().to_owned())
}

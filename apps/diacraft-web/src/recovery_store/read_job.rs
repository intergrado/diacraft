//! The drawing of a copy that the window opens from the list.

use std::sync::mpsc::{Receiver, Sender};

use diacraft_ui_egui::StoreRefusal;

use super::stored_copy::drawing_place;
use super::{Desk, IS_GONE, IS_OPEN_ELSEWHERE, Look, OwnCopy, Progress, StoredCopy, poll, send, words_of};
use crate::browser_store::{Field, Record};

/// The drawing of a copy that the window opens from the list. The page takes the copy's lock first: another page that has it open keeps it.
pub(super) struct ReadJob {
    id: String,
    stage: Stage,
    answer: Sender<Result<Vec<u8>, String>>,
}

/// How far a read is.
enum Stage {
    Looking(Look),
    Claiming(StoredCopy, Receiver<bool>),
    Reading(StoredCopy, Receiver<Result<Option<Record>, StoreRefusal>>),
}

impl ReadJob {
    pub(super) fn begin(desk: &Desk<'_>, id: String, answer: Sender<Result<Vec<u8>, String>>) -> ReadJob {
        ReadJob { id, stage: Stage::Looking(Look::begin(desk)), answer }
    }

    pub(super) fn step(&mut self, desk: &mut Desk<'_>) -> Progress {
        match &mut self.stage {
            Stage::Looking(look) => match look.answer(desk) {
                None => Progress::Waits,
                Some(Err(refusal)) => self.ended(Err(words_of(refusal))),
                Some(Ok(copies)) => match copies.into_iter().find(|copy| copy.id == self.id) {
                    Some(copy) if copy.held => self.ended(Err(IS_OPEN_ELSEWHERE.to_owned())),
                    Some(copy) => {
                        self.stage = Stage::Claiming(copy, desk.page.claim(&self.id));
                        Progress::Moved
                    }
                    None => self.ended(Err(IS_GONE.to_owned())),
                },
            },
            Stage::Claiming(copy, answer) => match poll(answer, || false) {
                None => Progress::Waits,
                Some(false) => self.ended(Err(IS_OPEN_ELSEWHERE.to_owned())),
                Some(true) => {
                    let copy = std::mem::take(copy);
                    if !desk.page.has_locks() {
                        // Its time is the lock. Nobody waits for the answer: a page that cannot say that it holds the copy reads it all the same.
                        drop(desk.database.change(vec![StoredCopy { written: desk.page.now(), ..copy.clone() }.put_details()]));
                    }
                    let (store, form) = drawing_place();
                    self.stage = Stage::Reading(copy, desk.database.read(store, &self.id, form));
                    Progress::Moved
                }
            },
            Stage::Reading(copy, answer) => {
                let Some(read) = poll(answer, || Err(StoreRefusal::Failed(super::NO_ANSWER.to_owned()))) else { return Progress::Waits };
                let read = read.map_err(words_of).and_then(|record| bytes_in(record).ok_or_else(|| IS_GONE.to_owned()));
                if read.is_ok() {
                    let copy = std::mem::take(copy);
                    let own = OwnCopy { info: copy.info, length: copy.length, since: Some(desk.page.now()), before: Some(copy.written) };
                    desk.own.insert(self.id.clone(), own);
                    desk.show_newest();
                } else {
                    desk.page.release(&self.id);
                }
                self.ended(read)
            }
        }
    }

    fn ended(&self, read: Result<Vec<u8>, String>) -> Progress {
        send(&self.answer, read);
        Progress::Over
    }
}

/// The drawing in `record`, `None` when the copy is not there.
fn bytes_in(record: Option<Record>) -> Option<Vec<u8>> {
    record?.into_iter().find_map(|(_, field)| match field {
        Field::Bytes(bytes) => Some(bytes),
        _ => None,
    })
}

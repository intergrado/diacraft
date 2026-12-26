//! A copy on its way into the database.

use std::sync::mpsc::{Receiver, Sender};

use diacraft_ui_egui::StoreRefusal;

use super::limits::make_room;
use super::stored_copy::delete;
use super::{Claims, Desk, Look, Progress, StoredCopy, poll, send};
use crate::browser_store::Step;

/// Why a copy is not written when those that living pages hold take all the room there is.
const ALL_HELD: &str = "the copies of the drawings that are open take all the room there is for them";

/// A copy on its way into the database: a look at what is there, the copies that go for it, and then the drawing, its details and what goes in one change. A page that is left makes that change at once,
/// with nothing taken away: the next write makes the room.
pub(super) struct WriteJob {
    copy: StoredCopy,
    bytes: Vec<u8>,
    stage: Stage,
    answer: Sender<Result<(), StoreRefusal>>,
}

/// How far a write is.
enum Stage {
    Begun,
    Looking(Look),
    /// The copies there are, and the locks of those that go.
    Clearing(Vec<StoredCopy>, Claims),
    /// The change is made. The locks of the copies that go with it are let go when it has ended.
    Changing(Receiver<Result<(), StoreRefusal>>, Vec<String>),
}

impl WriteJob {
    /// The drawing `bytes` and its details `copy`, which this page holds.
    pub(super) fn begin(copy: StoredCopy, bytes: Vec<u8>, answer: Sender<Result<(), StoreRefusal>>) -> WriteJob {
        WriteJob { copy, bytes, stage: Stage::Begun, answer }
    }

    pub(super) fn step(&mut self, desk: &mut Desk<'_>) -> Progress {
        if desk.leaving && !matches!(self.stage, Stage::Changing(..)) {
            self.let_locks_go(desk);
            return self.change(desk, Vec::new());
        }
        match &mut self.stage {
            Stage::Begun => {
                self.stage = Stage::Looking(Look::begin(desk));
                Progress::Moved
            }
            Stage::Looking(look) => match look.answer(desk) {
                None => Progress::Waits,
                Some(Ok(copies)) => self.clear(desk, copies),
                Some(Err(refusal)) => self.refused(refusal),
            },
            Stage::Clearing(copies, claims) => {
                if !claims.are_answered() {
                    return Progress::Waits;
                }
                if claims.refused.is_empty() {
                    let granted = std::mem::take(&mut claims.granted);
                    return self.change(desk, granted);
                }
                claims.release(desk);
                let mut copies = std::mem::take(copies);
                copies.iter_mut().for_each(|copy| copy.held |= claims.refused.contains(&copy.id));
                self.clear(desk, copies)
            }
            Stage::Changing(answer, freed) => {
                let Some(ended) = poll(answer, || Err(StoreRefusal::Failed(super::NO_ANSWER.to_owned()))) else { return Progress::Waits };
                desk.release_all(freed);
                if ended.is_ok() {
                    desk.gone.forget(freed);
                    self.is_kept(desk);
                }
                send(&self.answer, ended);
                Progress::Over
            }
        }
    }

    /// Whether this is the copy `id` and the database has not been asked to take it: it is then dropped. The window is told that it is written, as what follows takes it away.
    pub(super) fn is_dropped(&self, desk: &Desk<'_>, id: &str) -> bool {
        if self.copy.id != id || matches!(self.stage, Stage::Changing(..)) {
            return false;
        }
        self.let_locks_go(desk);
        send(&self.answer, Ok(()));
        true
    }

    /// Asks for the locks of those of `copies` that go for this one, or makes the change when none does.
    fn clear(&mut self, desk: &Desk<'_>, copies: Vec<StoredCopy>) -> Progress {
        match make_room(&copies, &self.copy.id, self.copy.length) {
            None => self.refused(StoreRefusal::Failed(ALL_HELD.to_owned())),
            Some(going) if going.is_empty() => self.change(desk, going),
            Some(going) => {
                self.stage = Stage::Clearing(copies, Claims::ask(desk, &going));
                Progress::Moved
            }
        }
    }

    /// Puts the copy in the database, and takes `going` away with the same change: it is there whole and they are gone, or nothing has changed.
    fn change(&mut self, desk: &Desk<'_>, going: Vec<String>) -> Progress {
        self.copy.written = desk.page.now();
        let mut steps: Vec<Step> = going.iter().flat_map(|id| delete(id)).collect();
        steps.extend(self.copy.put(std::mem::take(&mut self.bytes)));
        self.stage = Stage::Changing(desk.database.change(steps), going);
        Progress::Moved
    }

    /// The database has the copy. One that the window has let go of meanwhile is not this page's any more.
    fn is_kept(&self, desk: &mut Desk<'_>) {
        if let Some(own) = desk.own.get_mut(&self.copy.id) {
            own.info.clone_from(&self.copy.info);
            own.length = self.copy.length;
            own.since = Some(self.copy.written);
            desk.show_newest();
        }
    }

    fn refused(&self, refusal: StoreRefusal) -> Progress {
        send(&self.answer, Err(refusal));
        Progress::Over
    }

    fn let_locks_go(&self, desk: &Desk<'_>) {
        if let Stage::Clearing(_, claims) = &self.stage {
            claims.release(desk);
        }
    }
}

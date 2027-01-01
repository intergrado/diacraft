//! The writes of the recovery copies of a window in a page: when each is made, what is said of one that the browser refuses, and the room it may take of the page's time.

use std::io;
use std::mem::replace;
use std::sync::Arc;
use std::time::Duration;

use diacraft_i18n::tl;
use egui::Context;

use super::{Ended, PageWrite};
use crate::app::DiacraftApp;
use crate::files::recovery::pace::{Pace, rest_after};
use crate::files::recovery::rounds::{self, Turn};
use crate::files::recovery::{CopyOf, DrawingCopy, NotWritten};
use crate::host::recovery_host::RecoveryStore;
use crate::host::store_refusal::StoreRefusal;
use crate::state::drawings::DrawingId;

impl DiacraftApp {
    /// Looks at every open drawing, and writes the copy whose turn it is ([`rounds`]). One is made in a frame, but for a page that is being left: it writes all that no copy holds.
    pub(super) fn write_due_page_copies(&mut self, ctx: &Context, store: &Arc<dyn RecoveryStore>) {
        let closing = store.closing();
        if closing {
            // The browser's beforeunload step ends what is typed once, before the copies are taken.
            self.finish_typing(Some(ctx));
        }
        let row = self.drawings.row().to_vec();
        let wait = Duration::from_secs(u64::from(self.follow_the_interval()) * 60);
        let leaving = store.leaving() || closing;
        let pace = Pace {
            now: self.clock.now(),
            due: Duration::ZERO,
            rest: self.recovery.pages.rest,
            busy: self.ui.edit.dragging() || self.reviewing() || self.is_modal_open(),
            leaving,
        };
        let mut due: Vec<bool> = row.iter().map(|id| self.is_page_write_due(ctx, &**store, *id, wait, pace)).collect();
        let front = row.iter().position(|id| self.drawings.front() == Some(*id));
        while let Some((at, turn)) = rounds::next(&due, front, self.recovery.turn) {
            self.recovery.turn = turn;
            let written = row.get(at).is_some_and(|id| self.write_page_copy(&**store, *id, wait));
            // Each is tried once in a frame.
            if let Some(tried) = due.get_mut(at) {
                *tried = false;
            }
            if written && !leaving {
                // The others have the frames after this one.
                ctx.request_repaint();
                return;
            }
        }
        // Nobody waits: the next round starts with the one in front.
        self.recovery.turn = Turn::default();
    }

    /// Whether the copy of the drawing `id` is to be written now. When it is not yet, a frame is asked for at the time it will be. The copy of a drawing with nothing to keep is let go. `wait` is
    /// the time between two copies, none when no copies are written, and `pace` what holds for every drawing.
    fn is_page_write_due(&mut self, ctx: &Context, store: &dyn RecoveryStore, id: DrawingId, wait: Duration, pace: Pace) -> bool {
        let of = CopyOf::from(id);
        // **A saved drawing is not safe before the browser has its file**: the engine calls it clean when the file is made, and the browser may still refuse it.
        if self.is_saved_and_handed_over(id) {
            self.retire_copies_of(&of);
            return false;
        }
        // The page closes by the person's answer, which let the drawing's copy go: one that is left now writes no new one.
        if self.saving.may_close && self.ends_without_copy(&of) {
            return false;
        }
        if wait.is_zero() {
            let own = self.let_checkpoint_go(&of);
            self.take_copies_away(own);
            return false;
        }
        if self.recovery.pages.forbidden {
            return false;
        }
        // The first copy of a drawing that is being worked on waits as long as the next ones. One that nobody sees is not worked on: its first copy is due at once.
        let first = if self.drawings.front() == Some(id) { wait } else { Duration::ZERO };
        let version = self.version_of_copy(&of);
        let Some((_, copy)) = self.session_and_copy(id) else { return false };
        // What the store holds already is not written again, and asks for no frame.
        if !copy.needs_write(&version) {
            return false;
        }
        store.prepare();
        let due = copy.due_at(pace.now, first);
        if pace.leaving {
            return !version.is(&copy.page.asked);
        }
        let own = copy.page.id.clone();
        if own.is_some_and(|own| self.recovery.pages.writes.iter().any(|write| write.id == own)) {
            // The answer comes first.
            return false;
        }
        match (Pace { due, ..pace }).wait() {
            Some(left) => {
                ctx.request_repaint_after(left);
                false
            }
            None => true,
        }
    }

    /// Whether nothing of the drawing `id` is left to keep: it and its master windows have no unsaved changes, no open box holds words of it, and the browser has taken the file of its last save.
    fn is_saved_and_handed_over(&self, id: DrawingId) -> bool {
        if self.has_words_in_the_box(&id.into()) {
            return false;
        }
        match self.drawings.parked(id).filter(|_| self.drawings.held() != Some(id)) {
            Some(parked) => !parked.session().drawing_needs_recovery() && !parked.is_unsaved(),
            None => !self.session.drawing_needs_recovery() && !self.save_is_not_handed_over(),
        }
    }

    /// Makes the copy of the drawing `id` and hands it to `store`: whether it was made. The time that took is counted.
    fn write_page_copy(&mut self, store: &dyn RecoveryStore, id: DrawingId, wait: Duration) -> bool {
        let (began, time) = (self.clock.now(), self.recent().now().as_second());
        let keep = self.to_keep(&CopyOf::from(id));
        let Some((_, copy)) = self.session_and_copy(id) else { return false };
        copy.due_after(began, wait);
        let Some(mut keep) = keep else { return false };
        keep.time.get_or_insert(time);
        copy.page.asked = keep.capture.version().clone();
        let name = copy.page.id.clone().unwrap_or_else(|| store.new_id());
        let title = keep.name.clone();
        match PageWrite::start(store, name.clone(), keep) {
            Ok(write) => {
                copy.page.id = Some(name);
                self.recovery.pages.writes.push(write);
            }
            Err(_) => {
                let told = replace(&mut copy.page.told_large, true);
                self.say_too_large(told, &title);
            }
        }
        self.count_the_time_since(began);
        true
    }

    /// Making the bytes of a copy began at `began` and has ended: the window makes none for a while ([`rest_after`]).
    fn count_the_time_since(&mut self, began: Duration) {
        let now = self.clock.now();
        self.recovery.pages.rest = rest_after(self.recovery.pages.rest, now, now.saturating_sub(began));
    }

    /// Takes what became of the writes that the store has answered.
    pub(super) fn take_ended_writes(&mut self, store: &Arc<dyn RecoveryStore>) {
        for (write, ended) in self.recovery.pages.ended_writes(&**store) {
            match ended {
                Ended::Answered(result) => self.page_write_answered(write, result),
                Ended::MadeRoom(gone) => {
                    self.drop_row(gone.as_ref());
                    self.write_once_more(&**store, write);
                }
            }
        }
    }

    /// The store has room now that it had not: the copy is handed over once more, unless its drawing has let it go.
    fn write_once_more(&mut self, store: &dyn RecoveryStore, mut write: PageWrite) {
        if self.copy_in_page(&write.id).is_none() {
            return;
        }
        let began = self.clock.now();
        let made = write.again(store);
        self.count_the_time_since(began);
        match made {
            Ok(()) => self.recovery.pages.writes.push(write),
            Err(_) => {
                let told = self.copy_in_page(&write.id).is_none_or(|copy| replace(&mut copy.page.told_large, true));
                self.say_too_large(told, &write.title);
            }
        }
    }

    /// The copy of the drawing, in front or behind, that the page's store has under `id`: none when it was let go.
    fn copy_in_page(&mut self, id: &str) -> Option<&mut DrawingCopy> {
        self.every_copy().find(|copy| copy.page.id.as_deref() == Some(id))
    }

    /// The store answered a write: the copy holds the version that was written, or the reason why there is none is said, once for each drawing.
    fn page_write_answered(&mut self, write: PageWrite, result: Result<(), StoreRefusal>) {
        let Some(copy) = self.copy_in_page(&write.id) else { return };
        let words = match result {
            Ok(()) => {
                copy.write_kept(write.version);
                return;
            }
            Err(StoreRefusal::Full) if replace(&mut copy.page.told_full, true) => return,
            Err(StoreRefusal::Full) => {
                // i18n: {name}: the name of a drawing.
                tl!("This browser has no room for a recovery copy of {name}. Save it to keep your changes.").replace("{name}", &shown(&write.title))
            }
            Err(StoreRefusal::Forbidden) => {
                if replace(&mut self.recovery.pages.forbidden, true) {
                    return;
                }
                tl!("This browser keeps no recovery copies here. Save often.").to_owned()
            }
            Err(StoreRefusal::Failed(why)) => {
                let words = NotWritten::of(&write.title, &io::Error::other(diacraft_engine::shown(&why, 200))).words;
                if !copy.is_new_failure(&words) {
                    return;
                }
                words
            }
        };
        self.set_notice(&words);
    }

    /// Says that the drawing `title` has no copy, as it is too large for one, unless that was `told`.
    fn say_too_large(&mut self, told: bool, title: &str) {
        if !told {
            // i18n: {name}: the name of a drawing.
            let words = tl!("{name} is too large for a recovery copy in the browser. Save it to keep your changes.").replace("{name}", &shown(title));
            self.set_notice(&words);
        }
    }
}

/// The name of a drawing, cut to what the status bar has room for.
fn shown(title: &str) -> String {
    diacraft_engine::shown(title, 200)
}

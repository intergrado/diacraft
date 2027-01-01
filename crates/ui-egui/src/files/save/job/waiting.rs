//! What goes on when a save has ended: a New, an Open or a close that was asked for while it ran, and the close whose question was answered Save.

use diacraft_engine::file_access::ScopeHandle;
use egui::Context;

use super::lock::save_under_way;
use crate::app::DiacraftApp;
use crate::files::save::Then;

/// What waits on a save, and the automation roots it was asked for under: it goes on in a later frame, and under them.
pub(super) struct Waiting {
    then: Then,
    scope: ScopeHandle,
}

impl DiacraftApp {
    /// Takes what waits on the save that is starting (`saving.after`): it goes with that save.
    pub(super) fn take_what_waits(&mut self) -> Option<Waiting> {
        let scope = std::mem::take(&mut self.saving.after_scope);
        self.saving.after.take().map(|then| Waiting { then, scope })
    }

    /// Puts `waiting` back to wait on what the person does next: the answer to a question about the save, or the save of another drawing.
    pub(super) fn keep_what_waits(&mut self, waiting: Option<Waiting>) {
        if let Some(Waiting { then, scope }) = waiting {
            self.saving.after = Some(then);
            self.saving.after_scope = scope;
        }
    }

    /// The save has ended: what waited on it goes on.
    pub(super) fn go_on_with(&mut self, ctx: &Context, waiting: Option<Waiting>) {
        let Some(Waiting { then, scope }) = waiting else { return };
        // The Don't Save answers given to a close stay.
        scope.run_beneath(|| if then.closes() { self.ask_on(ctx, then) } else { self.ask_then(ctx, then) });
    }

    /// Holds `then` back while a save is under way that it has to wait for: the window's close waits for every save, the close of a drawing for its own, and a New or an Open for that of the
    /// drawing in front. → whether it waits.
    pub(in crate::files::save) fn waits_for_a_save(&mut self, ctx: &Context, then: &Then) -> bool {
        let drawing = match then {
            Then::Close => {
                let is_held = self.saving_now();
                if is_held && !self.a_save_closes_the_window() {
                    self.wait_for_the_file(ctx);
                }
                return is_held;
            }
            Then::CloseDrawing(id) | Then::CloseMaster(id, _) => Some(*id),
            _ => self.drawings.front(),
        };
        let Some(save) = self.saving.saves.running.iter_mut().find(|save| Some(save.drawing) == drawing) else { return false };
        match &save.then {
            None => save.then = Some(Waiting { then: then.clone(), scope: ScopeHandle::capture() }),
            // Asked for once more.
            Some(waiting) if waiting.then == *then => {}
            Some(_) => self.set_notice(&save_under_way()),
        }
        true
    }

    /// Whether the window closes when a save under way has worked, as the person answered Save to its question.
    pub(crate) fn a_save_closes_the_window(&self) -> bool {
        let saves = &self.saving.saves;
        let waiting = saves.running.iter().map(|save| &save.then).chain(saves.queued.iter().map(|queued| &queued.then));
        waiting.flatten().any(|waiting| waiting.then == Then::Close)
    }

    /// A save was refused that the window's close waits for. The person's close waits for what they do about the save, and a program's is called off.
    pub(super) fn take_waiting_close(&mut self) -> Option<Waiting> {
        self.let_the_wait_go().then(|| Waiting { then: Then::Close, scope: ScopeHandle::default() })
    }
}

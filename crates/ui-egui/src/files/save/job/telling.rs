//! What is told of a save that has ended, and to whom: its answer to a program, and to the person a question or a message over the drawing it is about.

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::{EngineError, Result, shown};
use diacraft_i18n::{reason, tl};
use egui::Context;
use serde_json::Value;

use super::ask::{Ask, Asker};
use super::waiting::Waiting;
use crate::app::DiacraftApp;
use crate::dialogs::ask::{SaveAgain, SaveWithout};
use crate::files::save::{WORDS_SHOWN, save_failure_text};
use crate::state::drawings::DrawingId;
use crate::window::sentence::sentence;

/// A save of a drawing behind that was refused. It is told over its drawing, once that is in front.
pub(super) struct Untold {
    pub(super) drawing: DrawingId,
    params: Value,
    error: EngineError,
    scope: ScopeHandle,
    then: Option<Waiting>,
}

impl DiacraftApp {
    /// The save `ask` of `drawing` has ended with `result`: tells whoever asked for it. `then` goes on when it has worked, and waits for what the person does when it was refused.
    pub(super) fn tell_the_end(&mut self, ctx: &Context, drawing: DrawingId, ask: Ask, then: Option<Waiting>, result: Result<Value>) {
        let Ask { params, name, asker, scope, .. } = ask;
        let error = match (asker, result) {
            (Asker::Program(reply), result) => {
                if let Err(error) = &result
                    && self.a_quit_waits()
                {
                    let words = save_failure_text(&name, error);
                    self.call_off_close(words.clone());
                    self.opening.banner = Some(words);
                }
                reply.give(result);
                // A close that waited for a program's save asks about what is not saved, as it would have.
                self.go_on_with(ctx, then);
                return;
            }
            (Asker::Person, Ok(_)) => {
                self.go_on_with(ctx, then);
                return;
            }
            (Asker::Person, Err(error)) => error,
        };
        if self.drawings.front() == Some(drawing) {
            let waiting = self.take_waiting_close().or(then);
            self.keep_what_waits(waiting);
            scope.run_beneath(|| self.tell_refusal(ctx, &params, error));
        } else {
            self.say_refused_behind(&name, &error);
            self.saving.saves.untold.push(Untold { drawing, params, error, scope, then });
        }
    }

    /// The save onto the file called `name`, of a drawing that is not in front, was refused with `error`: said in the status bar, and the window stays open.
    fn say_refused_behind(&mut self, name: &str, error: &EngineError) {
        self.call_off_close(save_failure_text(name, error));
        // i18n: {name}: a file's name. Said of a drawing in a tab that is not the one on view.
        self.set_notice(&tl!("{name} was not saved. Show its drawing to see why.").replace("{name}", name));
    }

    /// Tells what is still to be told of the drawing in front, once nothing else is asked. What was to be told of a drawing that was closed is let go.
    pub(super) fn tell_untold(&mut self, ctx: &Context) {
        let front = self.drawings.front();
        let (drawings, untold) = (&self.drawings, &mut self.saving.saves.untold);
        untold.retain(|untold| Some(untold.drawing) == front || drawings.parked(untold.drawing).is_some());
        let Some(at) = untold.iter().position(|untold| Some(untold.drawing) == front) else { return };
        if self.is_modal_open() || self.file_dialog().is_some() || self.saving.after.is_some() {
            return;
        }
        let Untold { params, error, scope, then, .. } = self.saving.saves.untold.remove(at);
        self.keep_what_waits(then);
        scope.run_beneath(|| self.tell_refusal(ctx, &params, error));
        ctx.request_repaint();
    }

    /// The person's save of the drawing in front with `params` was refused with `error`. A file that changed on the disk, macros that the type cannot hold and a model with more in it are asked about,
    /// and what waits on the save waits for the answer. Anything else is a failure, told over the drawing.
    pub(super) fn tell_refusal(&mut self, ctx: &Context, params: &Value, error: EngineError) {
        let Some(path) = params.get("path").and_then(Value::as_str) else {
            match error {
                EngineError::ChangedOnDisk { .. } => self.ask_changed(ctx, SaveAgain::InPlace),
                other => self.save_failed(&other),
            }
            return;
        };
        let said = |key: &str| params.get(key) == Some(&Value::Bool(true));
        let (force, drop_macros) = (said("force"), said("drop_macros"));
        match error {
            EngineError::ChangedOnDisk { .. } => self.ask_changed(ctx, SaveAgain::As { path: path.to_owned(), drop_macros }),
            EngineError::MacrosNotAllowed { msg, .. } if !drop_macros => self.ask_about_macros(ctx, path, force, &msg),
            other => self.save_as_refused(ctx, other, path, force, drop_macros),
        }
    }

    /// The type of `text` cannot hold the drawing's macro project, as `msg` says: asks what to do, and keeps what to do afterwards (`saving.after`) until it is answered.
    fn ask_about_macros(&mut self, ctx: &Context, text: &str, force: bool, msg: &str) {
        let keep_as = self.macro_enabled_name(text);
        self.saving.macros = Some(SaveWithout { path: text.to_owned(), force, words: sentence(&shown(&reason(msg), WORDS_SHOWN)), keep_as });
        self.saving.macros_scope = ScopeHandle::capture();
        ctx.request_repaint();
    }
}

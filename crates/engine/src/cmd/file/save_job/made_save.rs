//! A save whose file is made: in memory, then written, and then what its session is told.

use std::sync::{Arc, Weak};

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::SaveJob;
use super::order::{After, Order};
use super::stage::{Stage, Told};
use super::verdict::Verdict;
use crate::Session;
use crate::cmd::CommandSpec;
use crate::cmd::file::Made;
use crate::cmd::file::made::{say_first, write_file};
use crate::cmd::file::save_plan::{self, STEPS_GONE, own_file_changed, stamp_of_target};
use crate::cmd::stencils::stencil_edit::open_the_copy;
use crate::error::{Result, failed};
use crate::file::{FileStamp, land_target};
use crate::file_access::ScopeHandle;
use crate::session::let_go::LetGo;

/// The field of an answer that says that the drawing was closed or replaced while it was saved.
pub(crate) const DRAWING_GONE: &str = "drawing_gone";

/// What the first warning of the answer says then.
const GONE: &str = crate::said!("the drawing was closed or replaced while it was being saved: the file holds it as it was when the save began");

/// **A save whose file is made in memory** ([`SaveJob::make`]) and then written ([`MadeSave::write`]). [`Session::finish_save`] tells the session of it. One that is let go of before it was
/// written has changed nothing.
pub struct MadeSave {
    order: Order,
    stage: Stage,
}

impl MadeSave {
    /// The save of `doc`, whose file is in memory.
    pub(super) fn made(order: Order, made: Made, doc: Arc<Document>) -> MadeSave {
        MadeSave { order, stage: Stage::Made(Box::new(made), doc) }
    }

    /// A save that has no room until the session lets go of `what`.
    pub(super) fn short(order: Order, what: LetGo) -> MadeSave {
        MadeSave { order, stage: Stage::Short(what) }
    }

    /// The command of the save.
    pub(crate) fn command(&self) -> &str {
        &self.order.cmd
    }

    /// The call of the frontend that began the save, to be journaled.
    pub(crate) fn journaled_call(&self) -> Option<(&'static CommandSpec, Value)> {
        self.order.call.clone()
    }

    /// The command that the frontend began and its params, for what it does after the command.
    #[must_use]
    pub fn call(&self) -> Option<(&'static str, Value)> {
        self.order.call.as_ref().map(|(spec, params)| (spec.id, params.clone()))
    }

    /// The folders automation may reach for this save, on any thread and in every call: those of whoever began it.
    pub(crate) fn scope(&self) -> ScopeHandle {
        self.order.around.scope()
    }

    /// **Writes the file**, the third call of a save, on any thread: to a temporary file beside the target that is renamed over it, so that what fails leaves the old file as it was. **The
    /// drawing's own file is looked at again first**, and is not replaced when something else has changed it. Nothing is written here for a file that the session keeps, for a save that waits
    /// for its room and for a check: [`Session::finish_save`] does the rest. The write goes through the gate of the thread, if it has one ([`crate::file::WriteGate`]).
    ///
    /// # Errors
    /// [`crate::EngineError::ChangedOnDisk`], and what the system refuses or the gate stops, in words. The file is still in memory then, and the call may be made again.
    pub fn write(&mut self) -> Result<()> {
        let MadeSave { order, stage } = self;
        order.around.run(&order.cmd, || write_to_disk(order, stage))
    }

    /// [`MadeSave::write`] inside the command that runs on this thread.
    pub(in crate::cmd) fn write_here(&mut self) -> Result<()> {
        write_to_disk(&self.order, &mut self.stage)
    }

    /// [`Session::finish_save`] inside the command that runs in `s`.
    pub(crate) fn finish_here(mut self, s: &mut Session) -> Result<Value> {
        match std::mem::replace(&mut self.order.after, After::Answer) {
            After::Answer => self.tell(s),
            After::Check => match self.stage {
                Stage::Made(made, _) => Ok(made.answer()),
                stage => stage.told(&self.order.cmd).map(|told| told.answer),
            },
            After::Stencil { id } => {
                let mut answer = self.tell(s)?;
                s.refile_stencil(&id);
                answer["stencil"] = json!(id);
                Ok(answer)
            }
            After::Copy { original, mut answer } => {
                self.keep(s)?;
                self.stage.told(&self.order.cmd)?;
                let (stencil, closed) = open_the_copy(s, &original, &self.order.path)?;
                answer["stencil"] = stencil;
                answer["closed"] = json!(closed.then_some(original));
                Ok(answer)
            }
        }
    }

    /// Tells the document the save was taken from, wherever `s` has it by now, and nobody when it is gone.
    fn tell(mut self, s: &mut Session) -> Result<Value> {
        let at = s.document_marked(&self.order.taken_from.mark);
        let now = at.as_ref().and_then(|id| s.document_of(id));
        let verdict = Verdict::of(address(&self.order.taken_from.version), now.as_ref().map_or(0, |doc| Arc::as_ptr(doc) as usize), now.is_some());
        drop(now);
        match (verdict, at) {
            (Verdict::Saved | Verdict::Behind, Some(id)) => {
                let cmd = self.order.cmd.clone();
                s.in_document(&cmd, &id, |s| self.tell_the_active(s, verdict))
            }
            _ => {
                self.keep(s)?;
                let Told { mut answer, .. } = self.stage.told(&self.order.cmd)?;
                answer[DRAWING_GONE] = json!(true);
                say_first(&mut answer, GONE);
                Ok(answer)
            }
        }
    }

    /// Tells the active document of `s`, which is the one the save was taken from.
    fn tell_the_active(mut self, s: &mut Session, verdict: Verdict) -> Result<Value> {
        if let Stage::Short(what) = self.stage {
            return self.again_with_room(s, what);
        }
        self.keep(s)?;
        let MadeSave { order, stage } = self;
        let Told { mut answer, saved, doc } = stage.told(&order.cmd)?;
        if verdict == Verdict::Saved {
            s.take_saved(&doc, *saved);
        } else {
            if let Some(title) = &order.title {
                s.call_the_drawing(&order.cmd, title)?;
            }
            s.take_saved_behind(&order.taken_from, &doc, *saved);
            answer["dirty"] = json!(true);
        }
        // No step of the history takes the name back.
        if let Some(title) = &order.title {
            s.keep_title(title);
        }
        Ok(answer)
    }

    /// Makes and writes the save here, of the drawing as it is now, once the session has let go of `what`. The answer's first warning says that the undo steps are gone.
    fn again_with_room(self, s: &mut Session, what: LetGo) -> Result<Value> {
        let steps = s.history().is_some_and(|history| history.undo_len() > 0 || history.redo_len() > 0);
        s.let_go(what);
        let Order { cmd, path, ask, title, .. } = self.order;
        let SaveJob { order, plan } = SaveJob::begin(s, &cmd, &path, ask)?.titled(title);
        let mut made = save_plan::make(&plan).map_err(|not| plan.refusal(not))?;
        if steps {
            made.say_first(STEPS_GONE);
        }
        let mut again = MadeSave::made(order, made, plan.taken.doc);
        again.write_here()?;
        again.tell_the_active(s, Verdict::Saved)
    }

    /// Writes a file that the session keeps: one of My Shapes, or in memory.
    fn keep(&mut self, s: &Session) -> Result<()> {
        let MadeSave { order, stage } = self;
        if !order.kept_by_session {
            return Ok(());
        }
        stage.write(|made| {
            refuse_a_changed_file(order, stamp_of_target(s, &made.target))?;
            let landed = write_file(s, &made.target, &made.bytes).map_err(|e| failed(&order.cmd, e))?;
            Ok((landed, stamp_of_target(s, &made.target)))
        })
    }
}

/// Writes the file of a save to the disk, unless it is the session's to write or none is to be written.
fn write_to_disk(order: &Order, stage: &mut Stage) -> Result<()> {
    if order.kept_by_session || matches!(order.after, After::Check) {
        return Ok(());
    }
    stage.write(|made| {
        refuse_a_changed_file(order, FileStamp::of_path(&made.target))?;
        let landed = land_target(&made.target, &made.bytes).map_err(|e| failed(&order.cmd, format!("the drawing could not be saved: {e}")))?;
        Ok((landed, FileStamp::of_path(&made.target)))
    })
}

/// Refuses to replace the drawing's own file when it looks otherwise `now` than it did when it was read or last written. A file that is gone is written again.
fn refuse_a_changed_file(order: &Order, now: Option<FileStamp>) -> Result<()> {
    match (order.own, now) {
        (Some(then), Some(now)) if then != now => Err(own_file_changed(&order.cmd)),
        _ => Ok(()),
    }
}

/// The version of a document as a number, which no other document has while the `Weak` is held.
fn address(version: &Weak<Document>) -> usize {
    version.as_ptr() as usize
}

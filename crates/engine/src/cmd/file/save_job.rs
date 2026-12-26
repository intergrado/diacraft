//! **A save in three calls** (`docs/architecture.md`, "A save in three calls"): begun in the session ([`Session::begin_save`]), made and written on any thread ([`SaveJob::make`],
//! [`MadeSave::write`]), and finished in the session ([`Session::finish_save`]). The commands that save are the same calls in a row ([`in_a_row`]).

mod made_save;
mod order;
mod stage;
mod surroundings;
mod verdict;

pub use made_save::MadeSave;

pub(crate) use made_save::DRAWING_GONE;
pub(in crate::cmd) use order::After;

use order::Order;
use std::path::Path;

use serde_json::Value;

use super::save_plan::{self, SAVE_HAS_ROOM, SaveAsk, SavePlan};
use super::unshown_objects;
use crate::Session;
use crate::cmd::CommandSpec;
use crate::error::{NotMade, Result, failed};

/// **A save that was begun**: everything that making the file needs, taken out of the session at once. It shares the drawing with the session and copies none of it, and may go to another
/// thread.
pub struct SaveJob {
    order: Order,
    plan: SavePlan,
}

/// The first call of a command that saves.
pub(crate) type BeginSave = fn(&mut Session, &Value) -> Result<SaveJob>;

impl SaveJob {
    /// Begins the save of the active document of `s` to `path`: judges the target, and refuses what can be told before anything is made.
    pub(in crate::cmd) fn begin(s: &Session, cmd: &str, path: &Path, ask: SaveAsk) -> Result<SaveJob> {
        let plan = save_plan::begin(s, cmd, path, ask)?;
        Ok(SaveJob { order: Order::of(s, &plan), plan })
    }

    /// The file calls the drawing `title`, and so does the session once the file is written.
    pub(in crate::cmd) fn titled(mut self, title: Option<String>) -> SaveJob {
        if let Some(title) = &title {
            self.plan.taken.call_it(title);
        }
        self.order.title = title;
        self
    }

    /// What the command does with the answer of the save.
    pub(in crate::cmd) fn then(mut self, after: After) -> SaveJob {
        self.order.after = after;
        self
    }

    /// The call of the frontend that began the save, which the journal of the session keeps.
    pub(crate) fn called_by(mut self, spec: &'static CommandSpec, params: Value) -> SaveJob {
        self.order.call = Some((spec, params));
        self
    }

    /// **Makes the file in memory**, reads it back and checks it: the second call of a save, on any thread. Nothing is written.
    ///
    /// # Errors
    /// What the command answers for a drawing that its writer refuses (a macro project the type cannot hold among them), in its words. A panic of the writer is an
    /// [`crate::EngineError::Internal`].
    pub fn make(self) -> Result<MadeSave> {
        let (around, cmd) = (self.order.around.clone(), self.order.cmd.clone());
        around.run(&cmd, || self.make_here())
    }

    /// [`SaveJob::make`] inside the command that runs on this thread.
    pub(in crate::cmd) fn make_here(self) -> Result<MadeSave> {
        let SaveJob { order, plan } = self;
        let made = match save_plan::make(&plan) {
            // What no shape shows goes with the drawing into the file: a person who asks what the save would do is told.
            Ok(made) if matches!(order.after, After::Check) => made.noting(unshown_objects::notes(plan.taken.source(), plan.taken.document())),
            Ok(made) => made,
            Err(not) => return SaveJob::without_room(order, &plan, not),
        };
        Ok(MadeSave::made(order, made, plan.taken.doc))
    }

    /// What becomes of a save whose file was `not` made.
    fn without_room(order: Order, plan: &SavePlan, not: NotMade) -> Result<MadeSave> {
        match (save_plan::lets_go(&plan.taken, &not), &order.after) {
            (Some(_), After::Check) => Err(failed(&plan.cmd, SAVE_HAS_ROOM)),
            // Only the session can let go of what it holds: its last call makes the file.
            (Some(what), After::Answer | After::Stencil { .. }) => Ok(MadeSave::short(order, what)),
            _ => Err(plan.refusal(not)),
        }
    }
}

/// The calls of a save that was begun, in a row on the session's own thread: what each command that saves does.
pub(in crate::cmd) fn in_a_row(s: &mut Session, job: SaveJob) -> Result<Value> {
    let mut made = job.make_here()?;
    made.write_here()?;
    made.finish_here(s)
}

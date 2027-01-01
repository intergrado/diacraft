//! What a save was asked for, kept beside the file while it is made.

use std::path::PathBuf;
use std::sync::Arc;

use serde_json::Value;

use super::surroundings::Surroundings;
use crate::cmd::CommandSpec;
use crate::cmd::file::save_plan::{SaveAsk, SavePlan};
use crate::cmd::my_shapes::place;
use crate::file::FileStamp;
use crate::memory::Hold;
use crate::session::saving::TakenFrom;
use crate::{Session, memfs};

/// What the command of a save does with its answer.
pub(in crate::cmd) enum After {
    /// It is the command's answer.
    Answer,
    /// Nothing is written: the command answers what the save would carry and lose.
    Check,
    /// The stencil `id`, open for editing, is listed again from its file, and the answer names it.
    Stencil { id: String },
    /// The drawing was a copy that the session has no more: the stencil file is opened for editing in the place of the stencil `original`, and is the `stencil` of this answer.
    Copy { original: String, answer: Value },
}

/// What a save was asked for, kept beside the file while it is made: where it goes, which drawing it was taken from and what its command does with the answer. It holds no drawing.
pub(super) struct Order {
    pub cmd: String,
    pub path: PathBuf,
    pub ask: SaveAsk,
    /// The name a Save As gives the drawing.
    pub title: Option<String>,
    pub after: After,
    /// The call of the frontend that began it; `None` inside a command.
    pub call: Option<(&'static CommandSpec, Value)>,
    pub taken_from: TakenFrom,
    /// How the drawing's own file looked when it was read or last written, for a save into it that does not replace a file that something else has changed.
    pub own: Option<FileStamp>,
    /// Whether the file is one of My Shapes or in memory, which the session's thread alone reaches.
    pub kept_by_session: bool,
    pub around: Surroundings,
    /// Counts the drawing in the process's total once its session has let go of it.
    _hold: Arc<Hold>,
}

impl Order {
    /// The order of the save `plan` of the active document of `s`, on the thread of the session.
    pub(super) fn of(s: &Session, plan: &SavePlan) -> Order {
        Order {
            cmd: plan.cmd.clone(),
            path: plan.path.clone(),
            ask: plan.ask,
            title: None,
            after: After::Answer,
            call: None,
            taken_from: plan.taken.taken_from.clone(),
            own: plan.own_stamp(),
            kept_by_session: memfs::active() || place::name_of(&plan.target).is_some(),
            around: Surroundings::of(s),
            _hold: Arc::clone(&plan.taken.hold),
        }
    }
}

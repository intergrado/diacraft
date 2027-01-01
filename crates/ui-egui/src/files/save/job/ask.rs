//! What a save was asked for with: its command, who asked, and the roots they asked under.

use diacraft_engine::file_access::ScopeHandle;
use serde_json::Value;

use crate::host::control::LaterReply;

/// The command of a save, and who asked for it.
pub(super) struct Ask {
    pub(super) command: &'static str,
    pub(super) params: Value,
    /// The name of the file it writes, as far as it is shown.
    pub(super) name: String,
    pub(super) asker: Asker,
    /// The automation roots it was asked for under: what is told of it in a later frame is under them as well.
    pub(super) scope: ScopeHandle,
}

pub(super) enum Asker {
    /// A refusal is a question to them, or the message over the drawing.
    Person,
    /// It is answered what the command answers, and nothing is asked.
    Program(LaterReply),
}

impl Ask {
    /// The save `command` with `params` onto the file called `name`, under the automation roots in force now.
    pub(super) fn new(command: &'static str, params: Value, name: String, asker: Asker) -> Ask {
        Ask { command, params, name, asker, scope: ScopeHandle::capture() }
    }

    pub(super) fn is_of_the_person(&self) -> bool {
        matches!(self.asker, Asker::Person)
    }
}

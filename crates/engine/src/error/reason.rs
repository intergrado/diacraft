//! The reason of an error alone, for a text that holds it.

use std::borrow::Cow;

use super::EngineError;

impl EngineError {
    /// Why the command did not run or finish, without the name of the command, which a person did not write. An unknown command is its name and a bug is reported with it, so these two
    /// give all their words.
    pub fn reason(&self) -> Cow<'_, str> {
        match self {
            EngineError::BadParams { msg, .. }
            | EngineError::Failed { msg, .. }
            | EngineError::PastSteps { msg, .. }
            | EngineError::CannotOpen { msg, .. }
            | EngineError::ChangedOnDisk { msg, .. }
            | EngineError::MacrosNotAllowed { msg, .. }
            | EngineError::RemovesUnread { msg, .. }
            | EngineError::StencilUnavailable { msg, .. }
            | EngineError::NotLoaded { msg, .. }
            | EngineError::FlowForbidden { msg, .. }
            | EngineError::Disabled { reason: msg, .. } => Cow::Borrowed(msg),
            EngineError::UnknownCommand(_) | EngineError::Internal { .. } => Cow::Owned(self.to_string()),
        }
    }
}

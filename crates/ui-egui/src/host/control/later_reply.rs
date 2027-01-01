//! The answer that a request waits for after the frame that took it: a save of a program, which another thread makes.

use std::sync::PoisonError;
use std::sync::mpsc::Sender;

use diacraft_engine::EngineError;
use serde_json::Value;

use super::{ControlReply, ControlRequest, ErrorFields};

/// Where the answer of a request goes when it is there. The caller is told that the window ended when this is let go of without one.
pub(crate) struct LaterReply {
    reply: Sender<ControlReply>,
    error_fields: ErrorFields,
}

impl LaterReply {
    /// Answers the request with what its command answered. The caller may have gone away meanwhile: there is nobody to tell then.
    pub(crate) fn give(self, result: diacraft_engine::Result<Value>) {
        let _ = self.reply.send(result.map_err(|e| self.words_of(&e)));
    }

    /// The words of `error`. What it says beside them is left for the caller's ticket, before the words are sent.
    fn words_of(&self, error: &EngineError) -> String {
        *self.error_fields.lock().unwrap_or_else(PoisonError::into_inner) = error.fields();
        error.to_string()
    }
}

impl ControlRequest {
    /// Where to answer this request once the frame that took it is over.
    pub(crate) fn later(&self) -> LaterReply {
        LaterReply { reply: self.reply.clone(), error_fields: self.error_fields.clone() }
    }
}

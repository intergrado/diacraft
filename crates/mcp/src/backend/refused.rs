//! Why a call did not work.

use diacraft_engine::EngineError;
use serde_json::{Map, Value};

/// Why a call did not work: the words, and what the error says to a program beside them (`docs/control-protocol.md`, "Protocol").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub words: String,
    /// `None` for an error that is its words alone.
    pub fields: Option<Map<String, Value>>,
}

impl From<String> for Refused {
    fn from(words: String) -> Refused {
        Refused { words, fields: None }
    }
}

impl From<EngineError> for Refused {
    fn from(error: EngineError) -> Refused {
        Refused { words: error.to_string(), fields: error.fields() }
    }
}

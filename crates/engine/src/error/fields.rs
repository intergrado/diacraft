//! What an error says to a program beside its words.

use serde_json::{Map, Value, json};

use super::EngineError;

impl EngineError {
    /// The fields that an answer to a program holds beside the words of this error: for a flow that BPMN forbids `reason`, `kind`, `from` and `to`, and for a file an importer does
    /// not take `refusal`, `refused` or `damaged`. `None` for an error that is its words alone.
    pub fn fields(&self) -> Option<Map<String, Value>> {
        let fields = match self {
            EngineError::FlowForbidden { reason, kind, from, to, .. } => {
                vec![("reason", json!(reason)), ("kind", json!(kind)), ("from", json!(from)), ("to", json!(to))]
            }
            EngineError::CannotOpen { refusal: Some(refusal), .. } => vec![("refusal", json!(refusal.word()))],
            _ => return None,
        };
        Some(fields.into_iter().map(|(name, value)| (name.to_owned(), value)).collect())
    }
}

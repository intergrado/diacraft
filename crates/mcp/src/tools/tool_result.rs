//! What a `tools/call` answers: a block of text, a picture for the tool that has one, and whether it is an error.

use diacraft_engine::prefs::hidden_escaped;
use serde_json::{Map, Value, json};

use super::Image;

/// What a `tools/call` answers: a block of text, a picture for the tool that has one, and whether it is an error. An error in
/// the tool's own work (a command that fails, an argument of the wrong type, a bug) is this, with `isError`, so the model can
/// read it and correct itself; it is not a protocol error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolResult {
    pub text: String,
    pub is_error: bool,
    pub image: Option<Image>,
    /// What an error says to a program beside its words.
    pub fields: Option<Map<String, Value>>,
}

impl ToolResult {
    /// The result as a `tools/call` reply carries it: the text block, then the image block when there is a picture. An error's fields are `structuredContent`, and a text block of the same
    /// JSON for a client that reads the blocks alone.
    pub fn to_value(&self) -> Value {
        let mut content = vec![json!({"type": "text", "text": self.text})];
        if let Some(image) = &self.image {
            content.push(json!({"type": "image", "data": image.data, "mimeType": image.mime}));
        }
        let Some(fields) = &self.fields else { return json!({"content": content, "isError": self.is_error}) };
        let fields = Value::Object(fields.clone());
        content.push(json!({"type": "text", "text": hidden_escaped(fields.to_string())}));
        json!({"content": content, "isError": self.is_error, "structuredContent": fields})
    }
}

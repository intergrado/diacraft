//! The `pdf` object of `file.export`: the choices of the Options dialog of Publish as PDF.

use serde_json::Value;

use crate::Result;
use crate::error::bad;
use crate::text::shown;

/// What the file holds and how it is written. A choice left out is what the dialog ticks at first.
#[derive(Clone, Copy)]
pub(super) struct Choices {
    pub(super) minimum_size: bool,
    pub(super) color_as_black: bool,
    pub(super) background: bool,
    pub(super) properties: bool,
    pub(super) tags: bool,
    pub(super) archive: bool,
}

impl Choices {
    /// The choices `p` asks for.
    pub(super) fn of(p: &Value, cmd: &str) -> Result<Choices> {
        let mut choices = Choices { minimum_size: false, color_as_black: false, background: true, properties: true, tags: true, archive: false };
        let map = match p.get("pdf") {
            None | Some(Value::Null) => return Ok(choices),
            Some(Value::Object(map)) => map,
            Some(_) => return Err(bad(cmd, "`pdf` must be an object of true or false choices")),
        };
        for (key, value) in map {
            let choice = match key.as_str() {
                "minimum_size" => &mut choices.minimum_size,
                "color_as_black" => &mut choices.color_as_black,
                "background" => &mut choices.background,
                "properties" => &mut choices.properties,
                "tags" => &mut choices.tags,
                "archive" => &mut choices.archive,
                other => return Err(bad(cmd, format!("`pdf` has no choice `{}`", shown(other, 32)))),
            };
            match value {
                Value::Null => {}
                Value::Bool(on) => *choice = *on,
                _ => return Err(bad(cmd, format!("`pdf.{key}` must be true or false"))),
            }
        }
        Ok(choices)
    }
}

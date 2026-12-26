//! What the window keeps of the diagram a drawing was made from (a draw.io diagram, an Excalidraw scene or a BPMN model), so that its first Save offers that type under its name.

use std::path::Path;

use serde_json::Value;

use crate::files::save_kinds::{BPMN_EXTENSION, DRAWIO_EXTENSION, DRAWIO_PNG, DRAWIO_SVG, EXCALIDRAW_EXTENSION};

/// What the window keeps of the diagram the drawing was made from, until another drawing is shown: the open's answer says it (`file.open`'s `file`), and the engine keeps none of it, since an
/// import is a new drawing with no file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiagramOrigin {
    /// The name of the file the drawing was opened from, as the person knows it; empty when it is not known.
    pub(crate) name: String,
    /// Whether the file stored its drawing compressed, so that a save of it keeps that form.
    pub(crate) compressed: bool,
    /// The type that Save offers first: the diagram's own, a diagram file, a diagram inside an image, an Excalidraw scene or a BPMN model.
    pub(crate) kind: &'static str,
}

impl DiagramOrigin {
    /// The origin a `file.open` result describes: a diagram opened as a new drawing, or `None` for any other file.
    pub(super) fn of(result: &Value, from: Option<&Path>) -> Option<DiagramOrigin> {
        let file = result.get("file").filter(|file| file.get("new_from_import").and_then(Value::as_bool) == Some(true))?;
        let form = file.get("form").and_then(Value::as_str);
        let kind = match (file.get("variant").and_then(Value::as_str)?, form) {
            (DRAWIO_EXTENSION, Some("svg")) => DRAWIO_SVG,
            (DRAWIO_EXTENSION, Some("png")) => DRAWIO_PNG,
            (DRAWIO_EXTENSION, _) => DRAWIO_EXTENSION,
            (EXCALIDRAW_EXTENSION, _) => EXCALIDRAW_EXTENSION,
            (BPMN_EXTENSION, _) => BPMN_EXTENSION,
            _ => return None,
        };
        let name = from.and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        Some(DiagramOrigin { name, compressed: form == Some("compressed"), kind })
    }
}

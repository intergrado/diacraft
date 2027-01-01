//! How a page is drawn as a picture: the type, and the choices `file.export` takes for it.

use diacraft_doc::Page;
use diacraft_render::LayerRule;
use diacraft_render::export::{Exported, TextMode};
use serde_json::{Value, json};

use super::picture::Picture;
use super::skipped_json;

/// How a page is drawn as a picture: the type, and the choices `file.export` takes for it.
pub(super) struct Drawing {
    pub(super) format: Picture,
    pub(super) dpi: Option<f64>,
    pub(super) text: TextMode,
    pub(super) transparent: bool,
    /// Whether the shapes a layer hides are written, not drawn: an SVG file of a page alone.
    pub(super) hidden: bool,
    /// Which layers show a shape, and whether what does not print is left out ([`Picture::layer_rule`]). The picture of an Excalidraw scene shows what the screen shows.
    pub(super) rule: LayerRule,
}

impl Drawing {
    /// A page as a save draws it, which has no choices of its own: 96 pixels to the inch, letters as text, on white paper.
    pub(super) fn plain(format: Picture) -> Drawing {
        Drawing { format, dpi: None, text: TextMode::AsText, transparent: false, hidden: false, rule: format.layer_rule() }
    }

    /// What `file.export` answers for the file it wrote of `page`; `hidden_shapes` for one that holds some.
    pub(super) fn answer(&self, page: &Page, exported: &Exported) -> Value {
        let mut answer = json!({
            "format": self.format.name(),
            "page": { "id": page.id, "name": page.name },
            "width": exported.width,
            "height": exported.height,
            "bytes": exported.bytes.len(),
            "skipped": skipped_json(&exported.skipped),
        });
        if exported.hidden_shapes > 0 {
            answer["hidden_shapes"] = json!(exported.hidden_shapes);
        }
        answer
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/file/drawing/tests.rs"]
mod tests;

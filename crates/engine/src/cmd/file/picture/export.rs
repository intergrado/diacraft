//! What `file.export` does for a picture of a page or of shapes, in any of its types, and what it answers.

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{Document, Page};
use diacraft_render::export::Exported;
use diacraft_render::page_paper_size;
use serde_json::{Value, json};

use super::ask::Ask;
use super::compressed::Compressed;
use super::part::Part;
use super::scope::Scope;
use super::{Picture, raster, vector};
use crate::Result;
use crate::Session;
use crate::cmd::file::drawing::Drawing;
use crate::cmd::file::{draw_page, export_renderer};
use crate::cmd::params::page_for;
use crate::error::{bad, failed};
use crate::file::write_target;

/// The keys that only a picture of a page or of shapes takes.
const PICTURE_KEYS: [&str; 5] = ["scope", "shapes", "options", "screen_ppi", "printer_ppi"];

/// A file that is no picture of shapes takes none of [`PICTURE_KEYS`].
pub(in crate::cmd::file) fn refuse_new_keys(p: &Value, cmd: &str) -> Result<()> {
    match PICTURE_KEYS.iter().find(|key| p.get(**key).is_some_and(|v| !v.is_null())) {
        None => Ok(()),
        Some(key) => Err(bad(cmd, format!("`{key}` is for a picture of a page or of shapes, which this file type is not"))),
    }
}

/// Writes the picture `drawing` names to `target`, as `p` asks.
pub(in crate::cmd::file) fn export(s: &mut Session, cmd: &str, p: &Value, target: &Path, page: Option<u32>, drawing: &Drawing) -> Result<Value> {
    let ask = Ask::of(cmd, p, drawing)?;
    let doc = s.document_or(cmd)?;
    let page = page_of(cmd, doc, page, &ask.scope)?;
    let (exported, ppi, part) = if ask.is_plain_page() {
        let dpi = (ask.picture == Picture::Png).then(|| drawing.dpi.unwrap_or(ask.screen_ppi));
        let exported = draw_page(cmd, doc, Some(page.id), &Drawing { dpi, ..*drawing })?.exported;
        let (width, height) = page_paper_size(doc, page.id).unwrap_or_default();
        (exported, dpi.map(|dpi| (dpi, dpi)), [0.0, 0.0, width, height])
    } else {
        let rule = ask.layer_rule();
        let part = Part::of(cmd, doc, page.id, &ask.scope, rule)?;
        let mut renderer = export_renderer();
        renderer.set_layer_rule(rule);
        let (exported, ppi) = if ask.raster.is_some() {
            let (exported, ppi) = raster::draw(cmd, &mut renderer, &part, &ask)?;
            (exported, Some(ppi))
        } else {
            (vector::draw(cmd, &mut renderer, &part, &ask)?, None)
        };
        (exported, ppi, [part.left, part.bottom, part.width, part.height])
    };
    // The writers' limits of bytes are on the plain file, so it is held to them before it is compressed.
    let packed = Compressed::of(target).map(|form| form.pack(cmd, &exported.bytes).map(|bytes| (form, bytes))).transpose()?;
    let written = packed.as_ref().map_or(exported.bytes.as_slice(), |(_, bytes)| bytes);
    write_target(target, written).map_err(|e| failed(cmd, format!("the picture could not be saved: {e}")))?;
    let mut answer = answer(drawing, page, &exported, &ask.scope, ppi, part);
    if let Some((form, bytes)) = &packed {
        answer["format"] = json!(form.word);
        answer["bytes"] = json!(bytes.len());
        answer["plain_bytes"] = json!(exported.bytes.len());
    }
    Ok(answer)
}

/// The page written: the one named, else for shapes chosen the first that holds them all, else the first that is not a background.
fn page_of<'d>(cmd: &str, doc: &'d Document, named: Option<u32>, scope: &Scope) -> Result<&'d Page> {
    let id = match scope {
        Scope::Selection(ids) => Some(page_for(doc, named, ids, cmd)?),
        _ => named,
    };
    match id {
        Some(id) => doc.page(id).ok_or_else(|| bad(cmd, format!("no page has id {id}"))),
        None => doc.first_foreground_page().map(Arc::as_ref).ok_or_else(|| bad(cmd, "the drawing has no pages")),
    }
}

/// The answer of a picture: what every picture answers, the part written, and for a raster one its pixels to the inch.
fn answer(drawing: &Drawing, page: &Page, exported: &Exported, scope: &Scope, ppi: Option<(f64, f64)>, part: [f64; 4]) -> Value {
    let mut answer = drawing.answer(page, exported);
    answer["scope"] = json!(scope.name());
    if let Some((x, y)) = ppi {
        answer["ppi"] = json!({ "x": x, "y": y });
    }
    let [left, bottom, width, height] = part;
    answer["part"] = json!({ "left": left, "bottom": bottom, "width": width, "height": height });
    answer
}

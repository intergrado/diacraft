//! Export one page as an editable scene or a picture containing that same scene.

use std::fmt::Write as _;
use std::path::Path;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use diacraft_render::Renderer;
use serde_json::{Value, json};

use super::{Drawing, Picture, draw_page, skipped_json};
use crate::error::{bad, failed};
use crate::file::{ExcalidrawExport, OpenFile, write_target};
use crate::{Result, Session};

/// Name used by the public Excalidraw PNG/SVG scene embedding protocol.
const SCENE_TYPE: &str = "application/vnd.excalidraw+json";
const MAX_IMAGE_BYTES: usize = 128 * 1024 * 1024;
const MAX_METADATA_BYTES: usize = 8 * 1024 * 1024;

pub(super) fn export(
    s: &Session,
    cmd: &str,
    p: &Value,
    target: &Path,
    format: ExcalidrawExport,
    page: Option<u32>,
    drawing: &Drawing,
) -> Result<Value> {
    if s.source().is_some_and(OpenFile::is_stencil) {
        return Err(bad(cmd, "a stencil cannot be exported as a scene"));
    }
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    let selected = match page {
        Some(id) => doc.page(id).ok_or_else(|| bad(cmd, format!("no page has id {id}")))?,
        None => doc.first_foreground_page().ok_or_else(|| bad(cmd, "the drawing has no pages"))?,
    };
    if super::flag(p, "compressed", cmd)? {
        return Err(bad(cmd, "`compressed` is only for draw.io exports"));
    }
    match format {
        ExcalidrawExport::Scene => {
            for key in ["dpi", "text", "transparent"] {
                if p.get(key).is_some_and(|value| !value.is_null()) {
                    return Err(bad(cmd, format!("`{key}` is an image option, not an editable scene option")));
                }
            }
        }
        ExcalidrawExport::Svg if drawing.dpi.is_some() => return Err(bad(cmd, "`dpi` is only for PNG")),
        ExcalidrawExport::Png if p.get("text").is_some_and(|value| !value.is_null()) => return Err(bad(cmd, "`text` is not a PNG option")),
        _ => {}
    }
    let scene = {
        let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
        crate::excalidraw::export_page(&mut renderer, doc, selected.id).map_err(|why| failed(cmd, why))?
    };
    let (mut width, mut height) = (scene.width, scene.height);
    let mut skipped = Vec::new();
    let bytes = match format {
        ExcalidrawExport::Scene => scene.bytes,
        ExcalidrawExport::Png | ExcalidrawExport::Svg => {
            let image = draw_page(cmd, doc, Some(selected.id), drawing)?.exported;
            (width, height) = (image.width, image.height);
            skipped = skipped_json(&image.skipped);
            let made = match drawing.format {
                Picture::Png => embed_png(&image.bytes, &scene.bytes),
                Picture::Svg => embed_svg(&image.bytes, &scene.bytes),
                Picture::Pdf => None,
            };
            made.ok_or_else(|| failed(cmd, "the image could not hold the editable scene within the export limits"))?
        }
    };
    skipped.extend(scene.notes.iter().map(|note| json!({"kind": "SceneApproximation", "count": 1, "first": note})));
    write_target(target, &bytes).map_err(|why| failed(cmd, format!("the scene could not be exported: {why}")))?;
    Ok(json!({
        "format": "excalidraw",
        "variant": format.extension(),
        "page": { "id": selected.id, "name": selected.name },
        "bytes": bytes.len(),
        "width": width,
        "height": height,
        "elements": scene.elements,
        "notes": scene.notes,
        "skipped": skipped,
    }))
}

/// PNG text is Latin-1. Escape the non-ASCII characters of the JSON as UTF-16 code units first, so that Unicode labels survive the text chunk.
fn ascii_json(scene: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(scene).ok()?;
    if text.len() > MAX_METADATA_BYTES {
        return None;
    }
    let mut ascii = String::new();
    for c in text.chars() {
        if c.is_ascii() {
            ascii.push(c);
        } else {
            for code in c.encode_utf16(&mut [0; 2]) {
                write!(ascii, "\\u{code:04x}").ok()?;
            }
        }
        if ascii.len() > MAX_METADATA_BYTES {
            return None;
        }
    }
    Some(ascii)
}

fn embed_png(png: &[u8], scene: &[u8]) -> Option<Vec<u8>> {
    let ascii = ascii_json(scene)?;
    diacraft_container::png_text::insert(png, SCENE_TYPE.as_bytes(), ascii.as_bytes(), MAX_IMAGE_BYTES)
}

fn embed_svg(svg: &[u8], scene: &[u8]) -> Option<Vec<u8>> {
    let scene = ascii_json(scene)?;
    // The picture is the SVG our renderer just produced. The payload is base64, so it cannot close a comment or insert markup.
    let text = std::str::from_utf8(svg).ok()?;
    let start = text.find("<svg")?;
    let tag_end = start.checked_add(text.get(start..)?.find('>')?)?.checked_add(1)?;
    let (head, rest) = svg.split_at_checked(tag_end)?;
    let payload = STANDARD.encode(scene.as_bytes());
    let metadata = format!(
        "<metadata><!-- payload-type:{SCENE_TYPE} --><!-- payload-version:1 --><!-- payload-start -->{payload}<!-- payload-end --></metadata>"
    );
    if svg.len().checked_add(metadata.len())? > MAX_IMAGE_BYTES {
        return None;
    }
    Some([head, metadata.as_bytes(), rest].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_text_json_recovers_non_latin_labels() {
        let scene = br#"{"type":"excalidraw"}"#;
        assert_eq!(ascii_json(scene).as_deref(), std::str::from_utf8(scene).ok());
        let source = r#"{"text":"Käse 星 😀"}"#;
        let ascii = ascii_json(source.as_bytes()).unwrap();
        assert!(ascii.is_ascii());
        assert_eq!(serde_json::from_str::<Value>(&ascii).unwrap(), json!({"text": "Käse 星 😀"}));
    }
}

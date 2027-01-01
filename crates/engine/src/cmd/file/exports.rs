//! Save As, Save and Export in the other file types: BPMN, draw.io, Excalidraw, a Mermaid flowchart, a presentation and a web page.

pub(super) mod bpmn;
pub(super) mod drawio;
pub(super) mod excalidraw;
pub(super) mod mermaid;
pub(super) mod pdf;
pub(super) mod presentation;
pub(super) mod webpage;

use std::borrow::Cow;
use std::path::Path;

use diacraft_doc::Document;
use serde_json::Value;

use super::Picture;
use crate::{Result, Session};

/// `file.export`, with the PNG of every SVG and WebP picture of what it writes drawn first: the export reads them from a copy of the drawing.
pub(super) fn export(s: &mut Session, p: &Value) -> Result<Value> {
    let drawn = s.document().and_then(|doc| drawn_for(doc, p));
    s.written_from(drawn, |s| super::export(s, p))
}

/// The copy of `doc` that the file of `p` is written from, when it shows pictures of pages and one of them lacks its PNG.
fn drawn_for(doc: &Document, p: &Value) -> Option<Document> {
    let path = Path::new(p.get("path")?.as_str()?);
    if !(Picture::of(path).is_some() || presentation::is_presentation(path) || webpage::is_web_page(path)) {
        return None;
    }
    let page = one_page(p, path);
    match crate::picture_standin::for_output(doc, page.as_ref().map(std::slice::from_ref)) {
        Cow::Owned(drawn) => Some(drawn),
        Cow::Borrowed(_) => None,
    }
}

/// The page a picture of one page is of, when `p` names it: its pictures and its backgrounds' are all that the file shows. `None` for every page.
fn one_page(p: &Value, path: &Path) -> Option<u32> {
    Picture::of(path)?;
    let scope = p.get("scope").and_then(Value::as_str);
    let publishes = p.get("pdf").is_some_and(|v| !v.is_null()) || !matches!(scope, None | Some("page" | "content" | "selection"));
    p.get("page").and_then(Value::as_u64).and_then(|page| u32::try_from(page).ok()).filter(|_| !publishes)
}

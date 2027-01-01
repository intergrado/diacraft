//! What the commands on a document as a whole answer about the document.

use diacraft_i18n::Lang;
use serde_json::{Value, json};

use super::unshown_objects;
use crate::cmd::optional_text;
use crate::error::internal;
use crate::solutions::process::settings;
use crate::{Result, Session, template};

/// `document.inspect`: the document, as [`describe`] gives it. With `language`, `source_template` also has the template's `name`, in English, and `shown`, the name in that language.
pub(super) fn inspect(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "document.inspect";
    let language = template::requested_language(ID, optional_text(p, "language", ID)?)?;
    let mut info = describe(ID, s)?;
    if let Some(language) = language {
        name_the_source(&mut info, s, language);
    }
    Ok(info)
}

/// → the document: `{title, version, pages: [{id, name, background}], history: {undo, redo}}`, the pages in the order they are numbered: the foreground pages first,
/// then the background pages, each in the file's order, so page N is the N-th.
pub(super) fn describe(cmd: &str, s: &Session) -> Result<Value> {
    let doc = s.document_or(cmd)?;
    let history = s.history().ok_or_else(|| internal(cmd, "a document without a history"))?;
    // In the order the pages are numbered (public issue #19), which is not the file's when it lists a background page first.
    let pages: Vec<Value> = doc.numbered_pages().map(|p| json!({ "id": p.id, "name": p.name, "background": p.background })).collect();
    let mut info = json!({
        "title": doc.title, "version": doc.version, "pages": pages,
        "history": { "undo": history.undo_len(), "redo": history.redo_len() },
    });
    if let Some((template, units)) = template::origin(doc) {
        info["source_template"] = json!({"id":template.id,"units":units.word()});
    }
    unshown_objects::answer(s, doc).into_iter().for_each(|said| info["unshown_objects"] = said);
    settings::inspected(doc).into_iter().for_each(|said| info["bpmn_settings"] = said);
    settings::inspected_details(doc).into_iter().for_each(|said| info["bpmn_details"] = said);
    Ok(info)
}

/// Adds the name of the template that the drawing says it was made from, and `shown`, that name in `language`.
fn name_the_source(info: &mut Value, s: &Session, language: Lang) {
    if let Some((found, _)) = s.document().and_then(template::origin) {
        info["source_template"]["name"] = json!(found.name);
        template::add_shown(&mut info["source_template"], Some(language));
    }
}

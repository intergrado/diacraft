//! `document_stencil.set` and `document_stencil.settings`: whether the Document Stencil shows with the drawing.
//!
//! The drawing keeps it in every format, and it is no undo step. A drawing that says nothing does not show it.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::{CommandSpec, has_document, set_view_setting};
use crate::error::{Result, bad, failed};
use crate::session::{DocId, DocKind};
use crate::stencil::{self, MasterEntry, OpenedStencil};
use crate::view;

/// A master of the drawing's Document Stencil as a drop finds it in the active document.
pub(in crate::cmd) enum DocumentMaster {
    /// The drawing is active: the instance names the drawing's own master.
    Own(MasterEntry),
    /// A master's window is active: the drawing's master is brought in as a stencil file's is, unless it is the window's own.
    Brought(Arc<OpenedStencil>, MasterEntry),
}

impl DocumentMaster {
    /// The master `key` of the Document Stencil for a drop in the active document. Refusals are in the words of `cmd`.
    pub(in crate::cmd) fn find(s: &Session, key: &str, cmd: &str) -> Result<DocumentMaster> {
        let in_master_window = s.active_kind() == DocKind::Master;
        let doc = if in_master_window { s.drawing_document().ok_or_else(|| failed(cmd, "no document open"))? } else { s.document_or(cmd)? };
        let opened = stencil::document_stencil::opened(doc);
        let entry = opened
            .find(key)
            .cloned()
            .ok_or_else(|| bad(cmd, format!("no master `{}` in the Document Stencil (see stencil.list)", crate::error::shown(key))))?;
        if !in_master_window {
            return Ok(DocumentMaster::Own(entry));
        }
        if let Some(words) = s.master_window_in_front(stencil::document_stencil::ID, entry.id) {
            return Err(failed(cmd, words));
        }
        Ok(DocumentMaster::Brought(Arc::new(opened), entry))
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "document_stencil.settings",
            "Document Stencil Settings",
            [],
            None,
            "none",
            has_document,
            settings
        ),
        cmd!(
            "document_stencil.set",
            "Show Document Stencil",
            ["Home", "Shapes"],
            None,
            "on: true or false, whether the Document Stencil shows with the drawing. It is kept with the drawing in every format and is no undo step: no undo turns it. \
             The answer is {on, held}",
            has_document,
            set
        ),
    ]
}

/// Whether the Document Stencil shows → `{on, held}`.
fn settings(s: &mut Session, _: &Value) -> Result<Value> {
    const ID: &str = "document_stencil.settings";
    let doc = s.document_of(&DocId::Drawing).ok_or_else(|| failed(ID, "no document open"))?;
    Ok(json!({ "on": view::document_stencil_on(&doc), "held": held(&doc) }))
}

/// Shows or hides the Document Stencil → `{on, held}`.
fn set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "document_stencil.set";
    s.in_document(ID, &DocId::Drawing, |s| set_view_setting(s, p, ID, view::document_stencil_on, held, view::set_document_stencil))
}

/// What the drawing holds: it says on, or it says nothing, which is off.
fn held(doc: &diacraft_doc::Document) -> Option<bool> {
    Some(view::document_stencil_on(doc))
}

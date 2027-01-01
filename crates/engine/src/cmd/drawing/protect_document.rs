//! `document.protection` and `document.protect`: the boxes of Protect Document.

use serde_json::{Value, json};

use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, has_document};
use crate::draw::protect::document_protection::DocumentProtection;
use crate::error::{Result, bad};
use crate::{Session, undo_label};

const PROTECT: &str = "document.protect";

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "document.protection",
            "Document Protection",
            ["Developer", "Show/Hide"],
            None,
            "none",
            has_document,
            protection
        ),
        cmd!(
            "document.protect",
            "Protect Document",
            ["Developer", "Show/Hide"],
            None,
            "styles: true or false, optional. No style is made, changed, renamed or deleted while it is on, and a shape may still take one; \
             shapes: true or false, optional. A shape whose LockSelect is set cannot be selected while it is on; \
             preview: true or false, optional. The picture the file holds is not made anew at a save while it is on, and a file with none gets none; \
             backgrounds: true or false, optional. No background page is changed, renamed or deleted while it is on; \
             masters: true or false, optional. No master is made, changed, renamed or deleted while it is on, and a drop still brings the master its shape uses. \
             Give at least one. A box that is not named stays. One undo step named Protect Document",
            has_document,
            protect
        ),
    ]
}

/// → `{styles, shapes, preview, backgrounds, masters}`.
fn protection(s: &mut Session, _p: &Value) -> Result<Value> {
    Ok(answer(DocumentProtection::of(s.document_or("document.protection")?)))
}

/// → `{styles, shapes, preview, backgrounds, masters, changed}`.
fn protect(s: &mut Session, p: &Value) -> Result<Value> {
    let styles = optional_bool(p, "styles", PROTECT)?;
    let shapes = optional_bool(p, "shapes", PROTECT)?;
    let preview = optional_bool(p, "preview", PROTECT)?;
    let backgrounds = optional_bool(p, "backgrounds", PROTECT)?;
    let masters = optional_bool(p, "masters", PROTECT)?;
    if [styles, shapes, preview, backgrounds, masters].iter().all(Option::is_none) {
        return Err(bad(PROTECT, "give at least one of styles, shapes, preview, backgrounds or masters"));
    }
    s.edit_if(undo_label::PROTECT_DOCUMENT, |doc| {
        let now = DocumentProtection::of(doc);
        let next = DocumentProtection {
            styles: styles.unwrap_or(now.styles),
            shapes: shapes.unwrap_or(now.shapes),
            preview: preview.unwrap_or(now.preview),
            backgrounds: backgrounds.unwrap_or(now.backgrounds),
            masters: masters.unwrap_or(now.masters),
        };
        let changed = next != now;
        if changed {
            next.put(doc);
        }
        let mut out = answer(next);
        if let Some(map) = out.as_object_mut() {
            map.insert("changed".to_owned(), json!(changed));
        }
        Ok((out, changed))
    })
}

fn answer(boxes: DocumentProtection) -> Value {
    json!({ "styles": boxes.styles, "shapes": boxes.shapes, "preview": boxes.preview, "backgrounds": boxes.backgrounds, "masters": boxes.masters })
}

//! `bpmn.detach_event`, and what `container.attach_edge` and `shape.drop` share with it: an event attached to an activity (`docs/commands/containers.md`).

use diacraft_doc::Document;
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_number, target_page, units_per_inch};
use crate::cmd::{CommandSpec, has_document, optional_text, required_u32};
use crate::draw::attached::{self, Side};
use crate::error::{Result, bad};

/// The undo step of an event attached to an activity.
pub(in crate::cmd) const ATTACH_EVENT: &str = crate::step!("Attach Event");

const DETACH_EVENT: &str = crate::step!("Detach Event");

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "bpmn.detach_event",
        "Detach Event",
        [],
        None,
        "id: whole number, the shape, a BPMN event that is attached to an activity; page: whole number, optional, the id of the page (default: the first page with the shape). The event stays where it is and no longer \
         follows the activity. Answers {id, page, detached}, and an event that is attached to nothing answers detached false and is no undo step. An event on the edge of an expanded sub-process comes off \
         the edge. A shape that is no event is refused",
        has_document,
        detach_event
    )]
}

fn detach_event(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "bpmn.detach_event";
    let id = required_u32(p, "id", ID)?;
    let page = target_page(s, p, &[id], ID)?;
    s.edit_if(DETACH_EVENT, |doc| {
        let is_detached = attached::detach_event(doc, page, id).map_err(|e| e.into_engine(ID))?;
        Ok((json!({"id": id, "page": page, "detached": is_detached}), is_detached))
    })
}

/// The side that the parameter `edge` names, and how far along it `along` says, in paper inches.
pub(in crate::cmd) fn place_of(p: &Value, cmd: &str) -> Result<(Side, Option<f64>)> {
    let word = optional_text(p, "edge", cmd)?.ok_or_else(|| bad(cmd, "missing `edge`"))?;
    let side = Side::ALL
        .into_iter()
        .find(|side| side.word() == word)
        .ok_or_else(|| bad(cmd, format!("`edge` is left, right, top or bottom, not `{}`", crate::error::shown(word))))?;
    Ok((side, optional_number(p, "along", cmd)?))
}

/// Adds to the answer `out` where the event `id` is glued to an activity: `attached_to`, `{activity, edge, along, point}` with `along` in paper inches. Nothing is added for another shape.
pub(in crate::cmd) fn note_attached(doc: &Document, page: u32, id: u32, out: &mut Value) {
    if let (Some(at), Some(map)) = (attached::attached_to(doc, page, id), out.as_object_mut()) {
        let along = at.along / units_per_inch(doc, page);
        map.insert("attached_to".to_owned(), json!({"activity": at.activity, "edge": at.side.word(), "along": along, "point": at.point}));
    }
}

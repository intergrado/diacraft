//! `shape.in_group`: another command run inside a group, so that what it makes becomes a member and what it looks for is among the members (
//! `docs/commands/shapes.md`). A window that shows a group alone runs its commands through it. The work is in `draw/group/inside.rs`.

use serde_json::{Map, Value};

use crate::cmd::params::target_page;
use crate::cmd::{CommandSpec, find_command, has_document, param_keys, required_text, required_u32};
use crate::draw::inside::Inside;
use crate::draw::is_group;
use crate::error::{Result, bad, failed, shown};
use crate::{EngineError, Session};

const ID: &str = "shape.in_group";

/// The batch, which runs inside a group when each of its steps does.
const BATCH: &str = "command.batch";

/// The families of commands that work on the shapes of one page and make some.
const FAMILIES: [&str; 3] = ["shape.", "connector.", "select."];

/// The commands of other families that put a shape on a page.
const MAKERS: [&str; 8] =
    ["callout.insert", "container.add", "data.create_shapes", "edit.paste", "edit.paste_external", "insert.picture", "snap.at", "text.box"];

/// The commands of the families that reach another page, that are about the whole page, or that would run inside themselves.
const NOT_INSIDE: [&str; 4] = [ID, "shape.link_off_page", "shape.move_off_page_breaks", "shape.rotate_diagram"];

/// The command that moves or copies shapes to another page: a copy to the page of the group runs inside it.
const TRANSFER: &str = "shape.transfer_page";

/// A command with no `params`.
static NO_PARAMS: Value = Value::Null;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "shape.in_group",
        "Run in a Group",
        [],
        None,
        "group: whole number, the id of the group; command: text, the id of the command to run inside it. A command that works on the shapes of a page runs there: those of the families shape, \
         connector and select, and callout.insert, container.add, data.create_shapes, edit.paste, edit.paste_external, insert.picture, snap.at and text.box. So does \
         command.batch when each of its steps does. Every other command is refused in words, as are shape.link_off_page, shape.move_off_page_breaks, shape.rotate_diagram, shape.in_group itself \
         and a shape.transfer_page that is no copy to the page of the group. A shape that the command puts on the page becomes the group's front member in the same undo step, which has the command's own name, and draws where it was put. \
         What the command looks for on the page (what a snap lines up with, what a selection takes, the neighbour of AutoConnect) it looks for among the members alone. A group that cannot take the \
         shape (one with LockGroup or inside one, one on a locked layer, a container of a design, a flipped one for a connector or a line) refuses the whole command in words, and nothing \
         is changed; params: object, optional, the parameters of the command. A page they name must be the group's, and is the group's when they name none; page: whole number, optional, the id of the page (default: the first page \
         holding the group). The answer is the command's own",
        has_document,
        run
    )]
}

/// Whether the command `id` with `params` may run inside a group of page `page`: a batch when each of its steps may.
pub fn runs_inside(id: &str, params: &Value, page: u32) -> bool {
    let may = |(id, params): &(&str, &Value)| takes(id, params) && !names_another_page(id, params, page);
    steps_of(id, params).is_some_and(|steps| !steps.is_empty() && steps.iter().all(may))
}

/// The commands of a batch, each with its parameters, or the one command itself. `None` for a batch that holds something else, a batch among them.
fn steps_of<'a>(id: &'a str, params: &'a Value) -> Option<Vec<(&'a str, &'a Value)>> {
    if id != BATCH {
        return Some(vec![(id, params)]);
    }
    let step = |step: &'a Value| {
        let command = step.get("command").and_then(Value::as_str).filter(|command| *command != BATCH)?;
        Some((command, step.get("params").unwrap_or(&NO_PARAMS)))
    };
    params.get("commands").and_then(Value::as_array)?.iter().map(step).collect()
}

/// Whether one command, which is no batch, may run inside a group. Of the commands that reach another page only the copy of shapes to a page may.
fn takes(id: &str, params: &Value) -> bool {
    if id == TRANSFER {
        return params.get("copy").and_then(Value::as_bool) == Some(true);
    }
    !NOT_INSIDE.contains(&id) && (FAMILIES.iter().any(|family| id.starts_with(family)) || MAKERS.contains(&id))
}

/// Whether the command makes or changes shapes of another page than `page`: the page it names, and for a copy to a page the one the copies go to. What is no whole number is left for the
/// command to refuse.
fn names_another_page(id: &str, params: &Value, page: u32) -> bool {
    let key = if id == TRANSFER { "to" } else { "page" };
    params.get(key).and_then(Value::as_u64).is_some_and(|named| named != u64::from(page))
}

/// Runs a command inside a group → the command's own answer.
fn run(s: &mut Session, p: &Value) -> Result<Value> {
    let group = required_u32(p, "group", ID)?;
    let command = required_text(p, "command", ID)?;
    let params = p.get("params").unwrap_or(&NO_PARAMS);
    let page = target_page(s, p, &[group], ID)?;
    let doc = s.document_or(ID)?;
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), group).ok_or_else(|| bad(ID, format!("page {page} has no shape {group}")))?;
    if !doc.shape(&at).is_some_and(|shape| is_group(shape)) {
        return Err(bad(ID, format!("shape {group} is not a group")));
    }
    let spec = find_command(command).ok_or_else(|| EngineError::UnknownCommand(shown(command)))?;
    let steps = steps_of(command, params).unwrap_or_default();
    if steps.is_empty() || !steps.iter().all(|(id, params)| takes(id, params)) {
        // i18n: command: the id of a command, which stays as it is, such as page.add.
        return Err(failed(ID, format!("`{command}` does not run inside a group: it works on more than the shapes of one page")));
    }
    if steps.iter().any(|(id, params)| names_another_page(id, params, page)) {
        return Err(bad(ID, format!("`params` names another page: group {group} is on page {page}")));
    }
    if !spec.journal {
        s.leave_unjournaled();
    }
    let mut params = params.clone();
    put_on_page(command, &mut params, page);
    let _inside = Inside { page, group }.enter();
    s.run_spec(spec, &params)
}

/// Names `page` in the parameters of a command, and of each step of a batch, that takes a page and names none: the page it would choose by itself may be another. A copy to a page names the
/// page it copies from, which is left as it is.
fn put_on_page(id: &str, params: &mut Value, page: u32) {
    if id == BATCH {
        for step in params.get_mut("commands").and_then(Value::as_array_mut).into_iter().flatten().filter_map(Value::as_object_mut) {
            let Some(id) = step.get("command").and_then(Value::as_str).map(str::to_owned) else { continue };
            put_on_page(&id, step.entry("params").or_insert(Value::Null), page);
        }
        return;
    }
    let takes_page = find_command(id).and_then(|spec| param_keys(spec.params).ok()).is_some_and(|keys| keys.contains(&"page"));
    if !takes_page || id == TRANSFER {
        return;
    }
    if params.is_null() {
        *params = Value::Object(Map::new());
    }
    if let Some(map) = params.as_object_mut().filter(|map| map.get("page").is_none_or(Value::is_null)) {
        map.insert("page".to_owned(), page.into());
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/shape/group/in_group/tests.rs"]
mod tests;

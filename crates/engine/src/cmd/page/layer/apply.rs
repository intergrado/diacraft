//! `layer.apply`: the changes a layer dialog makes, as one command and one undo step. A batch is a program's request and holds at most 256 commands
//! (`MAX_BATCH_STEPS`), while a page holds [`MAX_LAYERS`] layers, so the dialogs do not send a batch: each array here holds what `layer.delete`,
//! `layer.set` or `layer.add` takes, at most [`MAX_LAYERS`] of them, and every entry is run as that command, with its checks.

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use super::page_of;
use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, has_document, optional_text};
use crate::draw::layers::MAX_LAYERS;
use crate::error::{Result, bad, failed, shown};
use crate::{EngineError, Session, find_command};

/// The name of the undo step when the call gives none.
const DEFAULT_LABEL: &str = crate::step!("Layer Properties");

/// What the runs of the entries made and removed, for the answer.
#[derive(Default)]
struct Tally {
    added: Vec<u32>,
    set: usize,
    removed: usize,
    shapes_deleted: u64,
    locked: BTreeSet<u64>,
    says: Option<String>,
}

/// The parts of a call, read before any of them runs.
struct Changes {
    delete: Vec<Value>,
    set: Vec<Value>,
    add: Vec<Value>,
    unreferenced: bool,
}

impl Tally {
    /// Counts the answer `value` of one run of `layer.delete`.
    fn deleted(&mut self, value: &Value) {
        self.removed = self.removed.saturating_add(value["removed"].as_array().map_or(0, Vec::len));
        self.shapes_deleted = self.shapes_deleted.saturating_add(value["shapes_deleted"].as_u64().unwrap_or(0));
        self.locked.extend(value["locked"].as_array().into_iter().flatten().filter_map(Value::as_u64));
        if self.says.is_none() {
            self.says = value["says"].as_str().map(str::to_owned);
        }
    }

    fn answer(self, page: u32) -> Value {
        let mut out = json!({"page": page, "added": self.added, "set": self.set, "removed": self.removed, "shapes_deleted": self.shapes_deleted});
        if let (false, Some(map)) = (self.locked.is_empty(), out.as_object_mut()) {
            map.insert("locked".to_owned(), json!(self.locked));
            if let Some(says) = self.says {
                map.insert("says".to_owned(), Value::String(says));
            }
        }
        out
    }
}

pub(super) fn spec() -> CommandSpec {
    cmd!(
        "layer.apply",
        "Apply Layer Changes",
        ["Home", "Editing", "Layers"],
        None,
        "page: whole number, optional, the id of the page (default: the first page that is not a background); delete: array, optional, at most 4096, each the parameters of \
         `layer.delete` without `page`; set: array, optional, at most 4096, each the parameters of `layer.set` without `page`; add: array, optional, at most 4096, each the \
         parameters of `layer.add` without `page`; unreferenced: true or false, optional (default false), then remove every layer no shape is on; label: text, optional, the \
         name of the one undo step (default \"Layer Properties\")",
        has_document,
        run
    )
}

/// Applies the changes → `{page, added, set, removed, shapes_deleted}`, with `locked` and `says` when a lock kept a shape.
fn run(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "layer.apply";
    let page = page_of(s, p, ID)?;
    let changes = Changes {
        delete: entries(p, "delete", page)?,
        set: entries(p, "set", page)?,
        add: entries(p, "add", page)?,
        unreferenced: optional_bool(p, "unreferenced", ID)?.unwrap_or(false),
    };
    let label = optional_text(p, "label", ID)?.unwrap_or(DEFAULT_LABEL);
    // A batch is a group of its own, and groups do not nest: in one, the edits join the batch's step, and a failure undoes the whole batch.
    if s.in_group() { run_changes(s, page, &changes) } else { s.grouped(label, |s| run_changes(s, page, &changes)) }
}
/// The entries of the array `key`, each made the parameters of its command on `page`. An entry is an object and names no page of its own.
fn entries(p: &Value, key: &str, page: u32) -> Result<Vec<Value>> {
    const ID: &str = "layer.apply";
    let items = match p.get(key) {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(items)) => items,
        Some(_) => return Err(bad(ID, format!("`{key}` must be an array of the parameters of its command"))),
    };
    if items.len() > MAX_LAYERS {
        return Err(bad(ID, format!("`{key}` holds at most {MAX_LAYERS} entries, not {}", items.len())));
    }
    items
        .iter()
        .enumerate()
        .map(|(at, item)| {
            let Value::Object(item) = item else {
                return Err(bad(ID, format!("`{key}` entry {at} must be an object")));
            };
            if item.contains_key("page") {
                return Err(bad(ID, format!("`{key}` entry {at} takes no `page`: the call's `page` is the one for all")));
            }
            let mut params: Map<String, Value> = item.clone();
            params.insert("page".to_owned(), json!(page));
            Ok(Value::Object(params))
        })
        .collect()
}

/// Removals, then changes, then new layers, then the layers no shape is on, which is the order the dialog's edits are made in: names are unique on a
/// page, so a removal does not move the layer that a later entry names.
fn run_changes(s: &mut Session, page: u32, changes: &Changes) -> Result<Value> {
    let mut tally = Tally::default();
    for (at, params) in changes.delete.iter().enumerate() {
        let done = step(s, "layer.delete", "delete", at, params)?;
        tally.deleted(&done);
    }
    for (at, params) in changes.set.iter().enumerate() {
        step(s, "layer.set", "set", at, params)?;
        tally.set = tally.set.saturating_add(1);
    }
    for (at, params) in changes.add.iter().enumerate() {
        let done = step(s, "layer.add", "add", at, params)?;
        tally.added.extend(done["id"].as_u64().and_then(|id| u32::try_from(id).ok()));
    }
    if changes.unreferenced {
        let done = step(s, "layer.delete", "unreferenced", 0, &json!({"page": page, "unreferenced": true}))?;
        tally.deleted(&done);
    }
    Ok(tally.answer(page))
}

/// Runs the command `id` with `params` as entry `at` of `key`, and names the entry if it fails.
fn step(s: &mut Session, id: &str, key: &str, at: usize, params: &Value) -> Result<Value> {
    const ID: &str = "layer.apply";
    let spec = find_command(id).ok_or_else(|| EngineError::UnknownCommand(shown(id)))?;
    s.run_spec(spec, params).map_err(|e| failed(ID, format!("`{key}` entry {at} failed: {e}")))
}

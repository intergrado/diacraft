//! `bpmn.resources`, `bpmn.resource_add`, `bpmn.resource_set` and `bpmn.resource_delete`: the drawing's list of roles and entities (`docs/commands/diagrams.md`, "Who does what in a BPMN drawing").

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, has_document, optional_text, required_text, required_u32};
use crate::error::{Result, bad, shown};
use crate::solutions::process::resources::{self, Kind, List, Usage};
use crate::undo_label;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "bpmn.resources", "Resources", [], None, "none", has_document, list),
        cmd!(
            "bpmn.resource_add",
            "Resources",
            [],
            None,
            "name: text, 1 to 100 characters without a semicolon or a line end, that no other resource has in any letter case; kind: text, optional, role (the default) or entity. Adds a resource at the end of the drawing's \
             list, which holds at most 256. Answers {resource, resources, unlisted}: the number of the new one, and the list as bpmn.resources gives it",
            has_document,
            add
        ),
        cmd!(
            "bpmn.resource_set",
            "Resources",
            [],
            None,
            "resource: whole number, the number of a resource of the list; name: text, optional, its new name, written on every activity that names it in the same undo step, on every page; kind: text, optional, role or \
             entity. Give a name, a kind or both. Answers {changed, resources, unlisted}: how many activities were rewritten, and the list as bpmn.resources gives it. What a resource is already is no undo step",
            has_document,
            set
        ),
        cmd!(
            "bpmn.resource_delete",
            "Resources",
            [],
            None,
            "resource: whole number, the number of a resource of the list; clear: true or false, optional, whether it is taken out of the activities that name it (default false, and one that activities name is refused, with \
             their number). Its data in the drawing's simulation goes in the same undo step. Answers {changed, entries, resources, unlisted}: how many activities were rewritten, how many entries of the simulation went, \
             and the list as bpmn.resources gives it",
            has_document,
            delete
        ),
    ]
}

/// → `{resources, unlisted}`: each resource with its number, its name, its kind and how many activities name it, and each name that activities show and the list lacks.
fn list(s: &mut Session, _: &Value) -> Result<Value> {
    told(s, "bpmn.resources", json!({}))
}

fn add(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "bpmn.resource_add";
    let name = required_text(p, "name", ID)?;
    let kind = kind_of(p, ID)?.unwrap_or_default();
    let resource = s.edit(undo_label::RESOURCES, |doc| resources::add(doc, name, kind).map_err(|problem| problem.into_engine(ID)))?;
    told(s, ID, json!({"resource": resource}))
}

fn set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "bpmn.resource_set";
    let resource = required_u32(p, "resource", ID)?;
    let (name, kind) = (optional_text(p, "name", ID)?, kind_of(p, ID)?);
    if name.is_none() && kind.is_none() {
        return Err(bad(ID, "give a `name`, a `kind` or both"));
    }
    let changed = s.edit_if(undo_label::RESOURCES, |doc| {
        let changed = resources::set(doc, resource, name, kind).map_err(|problem| problem.into_engine(ID))?;
        Ok((changed.unwrap_or(0), changed.is_some()))
    })?;
    told(s, ID, json!({"changed": changed}))
}

fn delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "bpmn.resource_delete";
    let resource = required_u32(p, "resource", ID)?;
    let clears = optional_bool(p, "clear", ID)?.unwrap_or(false);
    let (changed, entries) =
        s.edit(undo_label::RESOURCES, |doc| resources::delete(doc, resource, clears).map_err(|problem| problem.into_engine(ID)))?;
    told(s, ID, json!({"changed": changed, "entries": entries}))
}

/// `answer` with the list as it is now.
fn told(s: &Session, cmd: &str, mut answer: Value) -> Result<Value> {
    let doc = s.document_or(cmd)?;
    let list = List::read(doc);
    let (used, unlisted) = Usage::of(doc).map_err(|problem| problem.into_engine(cmd))?.told(&list);
    let resources = list.items.iter().zip(used);
    let resources = resources.map(|(one, used)| json!({"resource": one.number, "name": one.name, "kind": one.kind.word(), "used": used}));
    answer["resources"] = resources.collect();
    answer["unlisted"] = unlisted.into_iter().map(|(name, used)| json!({"name": name, "used": used})).collect();
    Ok(answer)
}

/// The kind that `p` gives, if it gives one.
fn kind_of(p: &Value, cmd: &str) -> Result<Option<Kind>> {
    let Some(word) = optional_text(p, "kind", cmd)? else { return Ok(None) };
    let kind = Kind::read(word).ok_or_else(|| bad(cmd, format!("there is no kind `{}`: a resource is a role or an entity", shown(word))))?;
    Ok(Some(kind))
}

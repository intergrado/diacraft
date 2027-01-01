//! `bpmn.raci` and `bpmn.raci_set`: who does an activity, who answers for it, who is asked before it and who is told after it (`docs/commands/diagrams.md`, "Who does what in a BPMN drawing").

use std::collections::HashSet;

use diacraft_doc::{Document, ShapeRef};
use serde_json::{Map, Value, json};

use crate::Session;
use crate::cmd::params::{known_keys, required_ids, target_page};
use crate::cmd::{CommandSpec, has_document};
use crate::draw::require_shape_indexed;
use crate::error::{Result, bad};
use crate::solutions::process::resources::{self, Role, RoleChange};
use crate::undo_label;

/// The most activities one call names.
const MAX_ACTIVITIES: usize = 4_096;

/// The two forms of a role beside the role itself, each an object of roles.
const ADD: &str = "add";
const REMOVE: &str = "remove";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "bpmn.raci",
            "Resources of an Activity",
            [],
            None,
            "ids: array of whole numbers, the activities, at most 4,096: tasks and sub-processes; page: whole number, optional, the id of the page (default: the first page with all of them). Answers {page, activities}, each \
             activity {id, name, responsible, accountable, consulted, informed} with an array of names for each role. A name may be one that the drawing's list lacks",
            has_document,
            raci
        ),
        cmd!(
            "bpmn.raci_set",
            "Resources of an Activity",
            [],
            None,
            "ids: array of whole numbers, the activities, at most 4,096: tasks and sub-processes; page: whole number, optional, the id of the page (default: the first page with all of them); responsible: array of names, \
             optional, who does the work from now on, each a name of the drawing's list in any letter case. An empty array empties the role, and a role that is not given stays; accountable: array of names, optional, who answers \
             for it; consulted: array of names, optional, who is asked before it; informed: array of names, optional, who is told when it is done; add: object, optional, {responsible, accountable, consulted, informed}, each \
             optional and an array of names put at the end of the role, whose other names stay; remove: object, optional, the same with names taken out of the role. It takes a name that the list lacks too. A role is given in \
             one of the three forms only, and holds at most 32 names. All of the activities change, in one undo step, or none. Answers {page, changed, activities}: how many activities changed, and the activities as \
             bpmn.raci gives them. What an activity says already is no undo step",
            has_document,
            raci_set
        ),
    ]
}

/// → `{page, activities}`.
fn raci(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "bpmn.raci";
    let (page, ids) = activities_of(s, p, ID)?;
    let activities = told(s.document_or(ID)?, page, &ids, ID)?;
    Ok(json!({"page": page, "activities": activities}))
}

/// → `{page, changed, activities}`.
fn raci_set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "bpmn.raci_set";
    let (page, ids) = activities_of(s, p, ID)?;
    let changes = changes_of(p, ID)?;
    let at = shapes_of(s.document_or(ID)?, page, &ids, ID)?;
    let changed = s.edit_if(undo_label::SHAPE_DATA, |doc| {
        let changed = resources::change(doc, &at, changes).map_err(|problem| problem.into_engine(ID))?;
        Ok((changed, changed > 0))
    })?;
    let activities = told(s.document_or(ID)?, page, &ids, ID)?;
    Ok(json!({"page": page, "changed": changed, "activities": activities}))
}

/// The page and the shapes that `p` names, each once.
fn activities_of(s: &Session, p: &Value, cmd: &str) -> Result<(u32, Vec<u32>)> {
    let mut ids = required_ids(p, "ids", cmd)?;
    if ids.len() > MAX_ACTIVITIES {
        return Err(bad(cmd, format!("`ids` must hold between 1 and {MAX_ACTIVITIES} shape ids")));
    }
    let mut known = HashSet::new();
    ids.retain(|id| known.insert(*id));
    Ok((target_page(s, p, &ids, cmd)?, ids))
}

fn shapes_of(doc: &Document, page: u32, ids: &[u32], cmd: &str) -> Result<Vec<ShapeRef>> {
    ids.iter().map(|id| require_shape_indexed(doc, page, *id).map_err(|problem| problem.into_engine(cmd))).collect()
}

fn told(doc: &Document, page: u32, ids: &[u32], cmd: &str) -> Result<Vec<Value>> {
    let read = resources::read(doc, &shapes_of(doc, page, ids, cmd)?).map_err(|problem| problem.into_engine(cmd))?;
    let activities = ids.iter().zip(read).map(|(id, (name, roles))| {
        let mut told = Map::from_iter([("id".to_owned(), json!(id)), ("name".to_owned(), json!(name))]);
        told.extend(Role::ALL.map(|role| (role.word().to_owned(), json!(roles.names(role)))));
        Value::Object(told)
    });
    Ok(activities.collect())
}

/// What `p` asks of the roles, each role once.
fn changes_of(p: &Value, cmd: &str) -> Result<Vec<(Role, RoleChange)>> {
    let mut changes: Vec<(Role, RoleChange)> = Vec::new();
    let forms = [(p, None), (p.get(ADD).unwrap_or(&Value::Null), Some(ADD)), (p.get(REMOVE).unwrap_or(&Value::Null), Some(REMOVE))];
    for (given, form) in forms {
        let given = match (given, form) {
            (Value::Null, _) => continue,
            (Value::Object(given), _) => given,
            (_, Some(form)) => return Err(bad(cmd, format!("`{form}` must be an object of roles"))),
            (_, None) => return Err(bad(cmd, "the parameters must be an object")),
        };
        if let Some(form) = form {
            let words = Role::ALL.map(Role::word);
            known_keys(given, &words, format_args!("`{form}`"), format_args!("it takes {}", words.join(", ")), cmd)?;
        }
        for role in Role::ALL {
            let Some(names) = names_of(given, role, form, cmd)? else { continue };
            if changes.iter().any(|(other, _)| *other == role) {
                return Err(bad(cmd, format!("`{}` is given twice: give a role as it is to be, in `{ADD}` or in `{REMOVE}`", role.word())));
            }
            let change = match form {
                Some(ADD) => RoleChange::Add(names),
                Some(_) => RoleChange::Remove(names),
                None => RoleChange::Replace(names),
            };
            changes.push((role, change));
        }
    }
    if changes.is_empty() {
        let words = Role::ALL.map(Role::word);
        return Err(bad(cmd, format!("give at least one role: {}, `{ADD}` or `{REMOVE}`", words.join(", "))));
    }
    Ok(changes)
}

/// The names that `given` has for `role`: `None` when it is left out or `null`.
fn names_of(given: &Map<String, Value>, role: Role, form: Option<&str>, cmd: &str) -> Result<Option<Vec<String>>> {
    let key = form.map_or_else(|| role.word().to_owned(), |form| format!("{form}.{}", role.word()));
    match given.get(role.word()) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(names)) => {
            let names: Option<Vec<String>> = names.iter().map(|name| name.as_str().map(str::to_owned)).collect();
            names.map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must hold names, each a text")))
        }
        Some(_) => Err(bad(cmd, format!("`{key}` must be an array of names"))),
    }
}

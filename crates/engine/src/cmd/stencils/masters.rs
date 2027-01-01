//! `master.rename`, the names of a master list, and the one function that says which masters a command's `stencil` names.
//!
//! A `stencil` left out, or `document`, names the drawing's own masters, which are always open for editing. A stencil that is open for editing names its masters
//! too (`stencil.new`, `stencil.edit`): the command runs in the stencil's document and the listing of the stencil is made again after it. Any other stencil is refused in words, a stencil
//! file that is open to read only and a stencil that comes with DiaCraft alike. A name is 1 to 255 characters with no control character. A name that another master of the list holds in any
//! case is no refusal: the master gets it with a point and a number. A rename writes `Name`. `NameU` stays, and a master that has none gets its old `Name` as one. The instances named for
//! the master take the new name.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Master, RawAttrs};
use serde_json::{Value, json};

use crate::cmd::{CommandSpec, has_document, optional_text, required_text};
use crate::error::{Result, bad, failed, shown};
use crate::session::DocId;
use crate::stencil::document_stencil::{self, Uses};
use crate::stencil::store::master_follow::follow_rename;
use crate::stencil::store::taken_names::{MAX_COMPARED_BYTES, TakenNames};
use crate::{Session, stencil, undo_label};

/// The most characters of a master's name.
const MAX_NAME_CHARS: usize = 255;

/// The most masters one call names.
const MAX_MASTERS_PER_CALL: usize = 256;

/// The words of a name that breaks the rule of [`check_name`].
const NAME_RULE: &str = "A master's name is 1 to 255 characters, with no control character.";

/// Which masters a command acts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// The drawing's own masters: the Document Stencil.
    Drawing,
    /// The masters of the stencil open for editing with this id (`stencil:<id>` among the documents).
    Stencil(String),
}

/// What writing a name does to the `NameU` of a master.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::cmd) enum Universal {
    /// `NameU` follows the new name when it equalled `Name`: a master that is made now.
    Follow,
    /// `NameU` stays as it is.
    Keep,
    /// The master has no `NameU`: the old `Name` becomes its `NameU`, which a `USE` and other drawings find it by from then on.
    Give(Arc<str>),
}

impl Target {
    /// The id the answer of a command gives for the stencil.
    pub(in crate::cmd) fn id(&self) -> &str {
        match self {
            Target::Drawing => document_stencil::ID,
            Target::Stencil(id) => id,
        }
    }

    /// The document whose masters these are.
    pub(in crate::cmd) fn owner(&self) -> DocId {
        match self {
            Target::Drawing => DocId::Drawing,
            Target::Stencil(id) => DocId::Stencil(id.clone()),
        }
    }

    /// The list of masters, as the words of a refusal name it.
    fn list_words(&self) -> String {
        match self {
            Target::Drawing => format!("the {}", document_stencil::TITLE),
            Target::Stencil(_) => "this stencil".to_owned(),
        }
    }

    /// Where a master is used, as the words of a refusal name it.
    pub(in crate::cmd) fn used_in(&self) -> &'static str {
        match self {
            Target::Drawing => "this drawing",
            Target::Stencil(_) => "this stencil",
        }
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "master.rename",
        "Rename Master",
        ["Home", "Shapes"],
        None,
        "stencil: text, optional, the id of the stencil whose master is renamed. It is `document` or left out for the drawing's own masters (the Document Stencil), which are always open for editing. It may also be a \
         stencil open for editing (stencil.new, stencil.edit), and no other stencil; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden master; name: text. \
         The name it takes, 1 to 255 characters with no control character. A name that another master of the stencil holds in any case is no refusal: the master gets it with a point and a number, such as star.1. \
         NameU stays, and a master that has none gets its old name as one. An instance whose own name is the old name, or the old name with a point and digits, takes the new name and keeps the digits, \
         unless another shape of its page holds it. Its NameU stays, and one with none gets its old name. A master that a USE finds by its name is refused when it has another universal name. \
         One undo step named Master Properties. The answer is {stencil, id, name, was, taken}: name is the name given, and taken is true when another master held the name asked for",
        has_document,
        rename
    )]
}

/// The refusal words of a stencil that comes with DiaCraft, built in or bundled, or `None` for any other id: it is changed through a copy of it.
pub(crate) fn shipped_words(id: &str) -> Option<String> {
    let title = stencil::named_stencil(id).map(|spec| spec.name).or_else(|| stencil::bundled_rows::find(id).map(|row| row.title))?;
    Some(format!(crate::said!("{name} comes with DiaCraft and cannot be changed: Save As makes a copy you can edit"), name = shown(title)))
}

/// The masters the `stencil` of a master command names, or the refusal in words. It is the one place that decides which stencils a master command may change.
pub(crate) fn resolve(s: &Session, named: Option<&str>, cmd: &str) -> Result<Target> {
    let Some(id) = named else { return Ok(Target::Drawing) };
    if id == document_stencil::ID {
        return Ok(Target::Drawing);
    }
    // A stencil that comes with DiaCraft, built in or bundled, is changed through a copy of it.
    if let Some(words) = shipped_words(id) {
        return Err(failed(cmd, words));
    }
    if DocId::is_stencil_id(id) && s.side_is_open(&DocId::Stencil(id.to_owned())) {
        return Ok(Target::Stencil(id.to_owned()));
    }
    match s.stencils().get(id) {
        Some(file) => Err(failed(cmd, format!("{} is not open for editing: choose Edit Stencil on its title first", shown(file.name())))),
        // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
        None => Err(bad(cmd, format!("no stencil `{}` is open (see stencil.list)", shown(id)))),
    }
}

/// Whether `name` is a master's name: 1 to 255 characters, with no control character, and not only white space. The words say what the rule is.
pub(crate) fn check_name(name: &str) -> std::result::Result<(), &'static str> {
    // A name of more bytes than the longest one can hold in characters is refused without a pass over it.
    if name.len() > MAX_NAME_CHARS.saturating_mul(4) {
        return Err(NAME_RULE);
    }
    let chars = name.chars().count();
    if chars == 0 || chars > MAX_NAME_CHARS || name.chars().any(char::is_control) || name.trim().is_empty() {
        return Err(NAME_RULE);
    }
    Ok(())
}

/// The master `key` names in `listed`, the listing of the masters of `target`, as a position in `Document::masters`: its `ID` or its name, a hidden master too.
pub(in crate::cmd) fn position(listed: &stencil::OpenedStencil, key: &str, cmd: &str, target: &Target) -> Result<usize> {
    let found = listed.find(key).map(|entry| entry.position);
    found.ok_or_else(|| bad(cmd, format!("no master `{}` in {} (see stencil.list)", shown(key), target.list_words())))
}

/// The first of a master's `Name` and `NameU` that is not blank.
pub(in crate::cmd) fn first_name(master: &Master) -> Option<&str> {
    [master.name.as_deref(), master.name_u.as_deref()].into_iter().flatten().map(str::trim).find(|n| !n.is_empty())
}

/// A master's name for words: its `Name`, else its `NameU`, else its `ID`.
pub(in crate::cmd) fn named(master: &Master) -> String {
    shown(&first_name(master).map_or_else(|| format!("Master {}", master.id), str::to_owned))
}

/// `wanted` when no master of `doc` holds it, else the first of `wanted.1`, `wanted.2` and so on that none does, as `Name` or `NameU`, in any case.
pub(crate) fn apart(doc: &Document, wanted: &str) -> String {
    TakenNames::of(doc).apart(wanted)
}

/// [`apart`] with the names of the master at `at` not counted.
pub(in crate::cmd) fn apart_except(doc: &Document, at: usize, wanted: &str) -> String {
    let last = doc.masters.len().saturating_mul(2).saturating_add(1);
    let held = held_names(doc, at, format!("{wanted}.{last}").to_lowercase().len());
    if !held.contains(&wanted.to_lowercase()) {
        return wanted.to_owned();
    }
    (1..=last).map(|k| format!("{wanted}.{k}")).find(|name| !held.contains(&name.to_lowercase())).unwrap_or_else(|| format!("{wanted}.{last}"))
}

// ---------------------------------------------------------------------------------------------------------------------------------------- rename

/// Renames the master → `{stencil, id, name, was, taken}`.
fn rename(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.rename";
    let key = crate::cmd::stencils::master_key(p, ID)?;
    let name = required_text(p, "name", ID)?;
    let target = resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    s.in_document(ID, &target.owner(), |s| rename_in_active(s, &key, name, &target))
}

/// Renames the master in the active document, the drawing or a stencil open for editing.
fn rename_in_active(s: &mut Session, key: &str, name: &str, target: &Target) -> Result<Value> {
    const ID: &str = "master.rename";
    check_name(name).map_err(|rule| bad(ID, rule))?;
    let doc = s.document_or(ID)?;
    let at = position(&document_stencil::opened(doc), key, ID, target)?;
    refuse_if_open(s, doc, at, target, ID)?;
    let given = apart_except(doc, at, name);
    check_name(&given).map_err(|rule| bad(ID, rule))?;
    let universal = universal_for(doc, at, ID)?;
    let id = doc.masters.get(at).map_or(0, |master| master.id);
    s.edit_if(undo_label::MASTER_PROPERTIES, |doc| {
        changing(doc, &[id], ID, |doc| {
            let slot = doc.masters.get_mut(at).ok_or_else(|| failed(ID, "the master is no longer there"))?;
            let master = Arc::make_mut(slot);
            let was = named(master);
            let old = instance_name(master);
            let mut changed = write_name(master, &given, &universal);
            if let Some(old) = old {
                changed |= follow_rename(doc, id, &old, &given);
            }
            Ok((json!({ "stencil": target.id(), "id": id, "name": given, "was": was, "taken": given != name }), changed))
        })
    })
}

/// The name an instance of `master` takes from it: its `Name`, else its `NameU`.
pub(in crate::cmd) fn instance_name(master: &Master) -> Option<Arc<str>> {
    master.name.clone().or_else(|| master.name_u.clone())
}

/// Makes `change`, which a person asked for, in the masters `ids` of `doc`: each one it changes gets a new `UniqueID` in the same step.
pub(in crate::cmd) fn changing<T>(
    doc: &mut Document,
    ids: &[u32],
    cmd: &str,
    change: impl FnOnce(&mut Document) -> Result<(T, bool)>,
) -> Result<(T, bool)> {
    if ids.is_empty() {
        return change(doc);
    }
    let before = doc.clone();
    let done = change(doc)?;
    if done.1 {
        stencil::renew_changed(doc, &before, ids).map_err(|problem| problem.into_engine(cmd))?;
    }
    Ok(done)
}

/// Refuses the master at `at` when a master window of it is open: the window would put its copy back over a new name, or over nothing, and its tab is named for the master.
pub(in crate::cmd) fn refuse_if_open(s: &Session, doc: &Document, at: usize, target: &Target, cmd: &str) -> Result<()> {
    open_words(s, doc, at, target).map_or(Ok(()), |words| Err(failed(cmd, words)))
}

/// The words of [`refuse_if_open`], or `None` when no window of the master is open.
pub(in crate::cmd) fn open_words(s: &Session, doc: &Document, at: usize, target: &Target) -> Option<String> {
    let master = doc.masters.get(at)?;
    s.master_window_of(&target.owner(), master.id, &master.mark)?;
    Some(format!(crate::said!("{master} is open in a master window: close the window first."), master = named(master)))
}

/// Whether another master than the one at `at` holds `name`, as its `Name` or its `NameU`, in any case.
pub(in crate::cmd) fn taken(doc: &Document, at: usize, name: &str) -> bool {
    let wanted = name.to_lowercase();
    doc.masters.iter().enumerate().filter(|(k, _)| *k != at).any(|(_, other)| {
        [other.name.as_deref(), other.name_u.as_deref()]
            .into_iter()
            .flatten()
            .any(|held| held.len() <= MAX_COMPARED_BYTES && held.to_lowercase() == wanted)
    })
}

/// The names that masters other than the one at `at` hold, as `Name` or `NameU`, in lower case, as [`taken`] compares them, and no longer than `longest` bytes: read once for a call that tries
/// many names, so that each name tried is one lookup and not a read of every master.
pub(in crate::cmd) fn held_names(doc: &Document, at: usize, longest: usize) -> HashSet<String> {
    doc.masters
        .iter()
        .enumerate()
        .filter(|(k, _)| *k != at)
        .flat_map(|(_, other)| [other.name.as_deref(), other.name_u.as_deref()])
        .flatten()
        .filter(|held| held.len() <= MAX_COMPARED_BYTES)
        .map(str::to_lowercase)
        .filter(|held| held.len() <= longest)
        .collect()
}

/// What the rename of the master at `at` does to its `NameU`, or the words that refuse the rename.
///
/// The `NameU` stays. A master with none is given its old `Name` as one, unless another master holds that name. A `USE` finds a master by its `Name` when no `NameU` of that name is there
/// (`MasterNames::find`): such a master is refused when the old `Name` cannot become its `NameU`, or it has another one, which is the name other drawings find it by.
pub(in crate::cmd) fn universal_for(doc: &Document, at: usize, cmd: &str) -> Result<Universal> {
    let Some(master) = doc.masters.get(at) else { return Ok(Universal::Keep) };
    let by_name = Uses::scan(doc).is_found_by_name_alone(master.id);
    let name = named(master);
    match (&master.name, &master.name_u) {
        (Some(old), None) if !taken(doc, at, old) => Ok(Universal::Give(Arc::clone(old))),
        (Some(_), None) if by_name => Err(failed(
            cmd,
            format!("{name} is found by name by a USE in a cell of this drawing, and another master holds that name too: nothing was renamed."),
        )),
        (_, Some(universal)) if by_name && master.name != master.name_u => Err(failed(
            cmd,
            format!(
                "{name} is found by name by a USE in a cell of this drawing, and it has another universal name: change that USE to name {}, then rename it.",
                shown(universal)
            ),
        )),
        _ => Ok(Universal::Keep),
    }
}

/// Writes the name: `Name`, `NameU` where it equalled `Name` and `universal` does not keep it, or the old `Name` where `universal` gives it, `IsCustomName` 1 and
/// `IsCustomNameU` 1 where `NameU` changed. → whether anything changed.
pub(in crate::cmd) fn write_name(master: &mut Master, name: &str, universal: &Universal) -> bool {
    let was = (master.name.clone(), master.name_u.clone(), master.raw.clone());
    let both = master.name == master.name_u && *universal != Universal::Keep;
    if let Universal::Give(old) = universal {
        master.name_u = Some(Arc::clone(old));
    }
    master.name = Some(Arc::from(name));
    if both {
        master.name_u.clone_from(&master.name);
    }
    set_raw(&mut master.raw, "IsCustomName", "1");
    if master.name_u != was.1 {
        set_raw(&mut master.raw, "IsCustomNameU", "1");
    }
    (master.name.clone(), master.name_u.clone(), master.raw.clone()) != was
}

/// Gives the attribute `name` the text `value`, at its place when it is there and after the others when not.
pub(in crate::cmd) fn set_raw(raw: &mut RawAttrs, name: &str, value: &str) {
    if raw.get(name) == Some(value) {
        return;
    }
    let mut pairs: Vec<(String, String)> = raw.iter().map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
    match pairs.iter_mut().find(|(n, _)| n == name) {
        Some(pair) => pair.1 = value.to_owned(),
        None => pairs.push((name.to_owned(), value.to_owned())),
    }
    *raw = RawAttrs::from_pairs(pairs);
}

/// The masters a call names: 1 to 256, each an `ID` or a name.
pub(in crate::cmd) fn master_keys(p: &Value, cmd: &str) -> Result<Vec<String>> {
    const SHAPE: &str = "`masters` must be an array of masters, each the id (a whole number) or the name (text) of one";
    let Some(Value::Array(items)) = p.get("masters") else { return Err(bad(cmd, SHAPE)) };
    if items.is_empty() {
        return Err(bad(cmd, "`masters` must name at least one master"));
    }
    if items.len() > MAX_MASTERS_PER_CALL {
        return Err(bad(cmd, "One call takes at most 256 masters."));
    }
    items
        .iter()
        .map(|item| match item {
            Value::String(text) => Ok(text.clone()),
            Value::Number(n) if n.is_u64() => Ok(n.to_string()),
            _ => Err(bad(cmd, SHAPE)),
        })
        .collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/stencils/masters/tests.rs"]
mod tests;

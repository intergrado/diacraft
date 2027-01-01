//! `master.delete` and `master.uses`: masters go and their instances stay as plain shapes, and a caller asks first what that would change.
//!
//! A master goes with its part, in one undo step. Its instances, at any depth, are made plain where they are and as big
//! as they were, and the pages are worked out again. A master is refused, with what uses it, when a style, a page, another master, a data
//! graphic or the document's sheet names it, or a shape names it by `USE` without being its instance; so is one that is open in a master window.
//! A pattern that shapes name goes all the same: their cells stay, and they are drawn plainly until a pattern of that name is there.
//! One master that is refused refuses the call, and so does a call that would change more shapes than an Update may.

use std::collections::HashSet;

use diacraft_doc::Document;
use serde_json::{Value, json};

use crate::cmd::masters::{self, Target, master_keys, named, position, resolve};
use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, has_document, optional_text};
use crate::error::{Result, failed};
use crate::master_window::UpdateCaps;
use crate::stencil::Pattern;
use crate::stencil::document_stencil::{self, Use, Uses};
use crate::stencil::store::master_unlink::Instances;
use crate::{Session, undo_label};

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "master.delete",
            "Delete Master",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, the id of the stencil whose masters go, as master.rename takes it; masters: array of the masters to delete, 1 to 256, each \
             the master's id (a whole number or its text) or its name; by_key: true or false, optional, true when the delete came from the Delete key, which names \
             the step Delete and not Delete Master. Every instance of a master, on any page and in any group, is made a plain shape, where it was and as big, and the \
             master goes. A master is refused, with what uses it, when a style, a page, another master, a data graphic or the document's sheet names it, when a shape \
             names it by USE without being its instance and it is no pattern, and while it is open in a master window. The shapes that name a fill pattern, a line pattern or a line end keep their cells \
             and are drawn with a solid fill or line, or with no line end. So is a call that would change more shapes \
             than an Update may. One master that is refused refuses the call, and nothing changes. One undo step brings back the masters with their ids, and the \
             shapes as they were. The answer is {stencil, deleted: [{id, name}], unlinked}: unlinked is the number of instances made plain",
            has_document,
            delete
        ),
        cmd!(
            query "master.uses",
            "Master Uses",
            [],
            None,
            "stencil: text, optional, as master.delete takes it; masters: array of masters, as master.delete takes them. The answer is {shapes, others}: the number \
             of instances a delete would make plain, and the words a delete would refuse with, or null when it would go through. It changes nothing",
            has_document,
            uses
        ),
    ]
}

/// Deletes the masters → `{stencil, deleted: [{id, name}], unlinked}`.
fn delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.delete";
    let keys = master_keys(p, ID)?;
    let by_key = optional_bool(p, "by_key", ID)?.unwrap_or(false);
    let target = resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    let label = if by_key { undo_label::DELETE } else { undo_label::DELETE_MASTER };
    s.in_document(ID, &target.owner(), |s| delete_in_active(s, &keys, &target, label))
}

/// What a delete of the masters would do → `{shapes, others}`.
fn uses(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.uses";
    let keys = master_keys(p, ID)?;
    let target = resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    s.in_document(ID, &target.owner(), |s| {
        let caps = s.master_update_caps();
        let doc = s.document_or(ID)?;
        let at = positions(doc, &keys, &target, ID)?;
        let instances = instances_of(doc, &at, &caps);
        Ok(json!({ "shapes": instances.total(), "others": refusal(s, doc, &at, &target, &instances) }))
    })
}

/// Deletes the masters from the active document, the drawing or a stencil open for editing, in one undo step named `label`.
pub(in crate::cmd) fn delete_in_active(s: &mut Session, keys: &[String], target: &Target, label: &str) -> Result<Value> {
    const ID: &str = "master.delete";
    let caps = s.master_update_caps();
    let doc = s.document_or(ID)?;
    let mut at = positions(doc, keys, target, ID)?;
    let instances = instances_of(doc, &at, &caps);
    if let Some(words) = refusal(s, doc, &at, target, &instances) {
        return Err(failed(ID, words));
    }
    let gone: Vec<Value> = at.iter().filter_map(|k| doc.masters.get(*k)).map(|m| json!({ "id": m.id, "name": named(m) })).collect();
    at.sort_unstable_by(|a, b| b.cmp(a));
    s.edit(label, |doc| {
        instances.unlink(doc).map_err(|e| e.into_engine(ID))?;
        for k in &at {
            doc.masters.remove(*k).ok_or_else(|| failed(ID, "the master is no longer there"))?;
        }
        Ok(())
    })?;
    Ok(json!({ "stencil": target.id(), "deleted": gone, "unlinked": instances.total() }))
}

/// The positions in `Document::masters` of the masters `keys` names, each once, in the order they are first named.
fn positions(doc: &Document, keys: &[String], target: &Target, cmd: &str) -> Result<Vec<usize>> {
    let listed = document_stencil::opened(doc);
    let mut at: Vec<usize> = Vec::with_capacity(keys.len());
    for key in keys {
        let found = position(&listed, key, cmd, target)?;
        if !at.contains(&found) {
            at.push(found);
        }
    }
    Ok(at)
}

/// The instances of the masters at `at`.
fn instances_of(doc: &Document, at: &[usize], caps: &UpdateCaps) -> Instances {
    let ids: HashSet<u32> = at.iter().filter_map(|k| doc.masters.get(*k)).map(|m| m.id).collect();
    Instances::find(doc, &ids, caps)
}

/// The words that refuse a delete of the masters at `at`, or `None` when it goes through.
fn refusal(s: &Session, doc: &Document, at: &[usize], target: &Target, instances: &Instances) -> Option<String> {
    let open = at.iter().find_map(|k| masters::open_words(s, doc, *k, target));
    open.or_else(|| used_words(doc, at, target, instances)).or_else(|| cap_words(doc, instances))
}

/// The words for the first master at `at` that something uses which a delete cannot make plain, with the count of what uses it.
fn used_words(doc: &Document, at: &[usize], target: &Target, instances: &Instances) -> Option<String> {
    let uses = Uses::scan(doc);
    if uses.is_cut() {
        return Some(format!(
            // i18n: used_in = This drawing | This stencil
            crate::said!("{used_in} is too large to check whether a master is used: nothing was deleted."),
            used_in = capital(target.used_in())
        ));
    }
    at.iter().filter_map(|k| doc.masters.get(*k)).find_map(|master| {
        let used = uses.of(master.id)?;
        // An instance is made plain. A shape that names the master by USE and is no instance of it keeps the master, but for a pattern.
        let is_pattern = master.pattern_flags.and_then(Pattern::of_flags).is_some();
        let shapes = if is_pattern { 0 } else { used.shapes.saturating_sub(instances.of(master.id)) };
        let words = users(Use { shapes, ..used });
        let (master, place) = (named(master), target.used_in());
        (!words.is_empty()).then(|| {
            if shapes > 0 {
                // i18n: place = this drawing | this stencil
                format!(crate::said!("{master} is used by {words} in {place}: delete them first"), master = master, words = words, place = place)
            } else {
                // i18n: place = this drawing | this stencil
                format!(crate::said!("{master} is used by {words} in {place}: change them first"), master = master, words = words, place = place)
            }
        })
    })
}

/// The words of a delete that would change more shapes than a cap allows.
fn cap_words(doc: &Document, instances: &Instances) -> Option<String> {
    let master = named(doc.master(instances.past_cap()?)?);
    Some(format!(crate::said!("Deleting {master} would change too many shapes at once: nothing was changed."), master = master))
}

/// `text` with its first letter a capital.
fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// Who uses a master, in words: `12 shapes`, `1 shape and 2 styles`, `1 page`, `2 shapes, 1 style and a data graphic`.
pub(in crate::cmd) fn users(used: Use) -> String {
    let count = |n: usize, one: &str, many: &str| match n {
        0 => None,
        1 => Some(format!("1 {one}")),
        _ => Some(format!("{n} {many}")),
    };
    let parts = [
        count(used.shapes, "shape", "shapes"),
        count(used.styles, "style", "styles"),
        count(used.pages, "page", "pages"),
        count(used.masters, "master", "masters"),
        count(used.document, "document sheet", "document sheets"),
        count(used.graphics, "data graphic", "data graphics"),
    ];
    let mut parts: Vec<String> = parts.into_iter().flatten().collect();
    match parts.pop() {
        Some(last) if parts.is_empty() => last,
        Some(last) => format!("{} and {last}", parts.join(", ")),
        None => String::new(),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/stencils/master_delete/tests.rs"]
mod tests;

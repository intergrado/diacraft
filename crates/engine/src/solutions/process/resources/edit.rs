//! The edits of the list, each with what it changes on the activities.

use diacraft_doc::Document;

use super::kind::Kind;
use super::list::List;
use super::names::{judged, key};
use super::resource::Resource;
use super::usage::Usage;
use super::write::{Rows, restore, write_all};
use super::{MAX_RESOURCES, store};
use crate::draw::Problem;
use crate::draw::sheet::unpaged::work_out_readers;
use crate::error::shown;
use crate::solutions::process::simulation::follow::forget_resource;

/// Adds a resource at the end of the list. → its number.
pub(crate) fn add(doc: &mut Document, name: &str, kind: Kind) -> Result<u32, Problem> {
    let mut list = List::read(doc);
    let name = free_name(&list, name, None)?;
    if list.items.len() >= MAX_RESOURCES {
        return Err(Problem::failed(format!("The drawing has {MAX_RESOURCES} resources, and its list holds no more.")));
    }
    let number = list.numbers.give().ok_or_else(|| Problem::failed("The drawing has no number left for another resource."))?;
    list.items.push(Resource { number, name, kind, has_row: false });
    write(doc, &list, None)?;
    Ok(number)
}

/// Gives the resource `number` another name, another kind or both. The new name goes into every row of an activity that holds the old one. → how many activities were rewritten; `None` when the
/// resource was so already.
pub(crate) fn set(doc: &mut Document, number: u32, name: Option<&str>, kind: Option<Kind>) -> Result<Option<usize>, Problem> {
    let mut list = List::read(doc);
    let place = list.place_of(number)?;
    let name = name.map(|name| free_name(&list, name, Some(number))).transpose()?;
    let Some(resource) = list.items.get_mut(place) else { return Ok(None) };
    let was = resource.clone();
    resource.name = name.unwrap_or_else(|| was.name.clone());
    resource.kind = kind.unwrap_or(was.kind);
    if *resource == was {
        return Ok(None);
    }
    let now = resource.name.clone();
    let changed = if now == was.name { 0 } else { rewrite(doc, &Usage::of(doc)?, &was.name, Some(&now))? };
    write(doc, &list, None)?;
    Ok(Some(changed))
}

/// Takes the resource `number` out of the list, and out of the drawing's simulation. One that activities name is refused, with their number, or with `clears` taken out of them too.
/// → how many activities were rewritten, and how many entries of the simulation went.
pub(crate) fn delete(doc: &mut Document, number: u32, clears: bool) -> Result<(usize, usize), Problem> {
    let mut list = List::read(doc);
    let place = list.place_of(number)?;
    let gone = list.items.remove(place);
    let usage = Usage::of(doc)?;
    let changed = match usage.count(&gone.name) {
        0 => 0,
        used if !clears => return Err(Problem::failed(in_use(&gone.name, used))),
        _ => rewrite(doc, &usage, &gone.name, None)?,
    };
    let entries = forget_resource(doc, number)?;
    write(doc, &list, Some(number))?;
    Ok((changed, entries))
}

/// The refusal of a delete that would leave `used` activities with a name the list lacks.
fn in_use(name: &str, used: usize) -> String {
    let name = shown(name);
    crate::counted!(
        used,
        "{name} is named by {n} activity. Remove it from that activity too?",
        "{name} is named by {n} activities. Remove it from them too?",
        name = name
    )
}

/// `name` as a resource may have it, the one of the number `but` or a new one. Refused, in words, when it is no name or another resource has it.
fn free_name(list: &List, name: &str, but: Option<u32>) -> Result<String, Problem> {
    let name = judged(name).map_err(|fault| Problem::bad(fault.words()))?;
    match list.named(name).filter(|other| Some(other.number) != but) {
        Some(other) => Err(Problem::bad(format!("The drawing already has a resource named {}.", shown(&other.name)))),
        None => Ok(name.to_owned()),
    }
}

/// Puts `to` in the place of `name` in every row of `usage` that holds it, or takes it out. → how many activities changed.
fn rewrite(doc: &mut Document, usage: &Usage, name: &str, to: Option<&str>) -> Result<usize, Problem> {
    let gone = key(name);
    let renamed = usage.activities.iter().map(|(at, roles)| (at, roles, roles.renamed(&gone, to)));
    let changed: Vec<_> = renamed.filter(|(_, was, now)| *was != now).map(|(at, _, now)| (at.clone(), now)).collect();
    if !changed.is_empty() {
        write_all(doc, &changed, Rows::AsTheyAre)?;
    }
    Ok(changed.len())
}

/// Writes the list, and works out what reads it: the lists that the activities offer, and any formula that names a row of it.
///
/// A row may name its resources by their places in the list, as a file of another program does. The recalculation would give such a row other names, so each activity keeps those it had.
fn write(doc: &mut Document, list: &List, gone: Option<u32>) -> Result<(), Problem> {
    let before = Usage::of(doc)?;
    let written = store::write(doc, list, gone)?;
    work_out_readers(doc, written)?;
    let moved = before.moved(doc);
    if moved.is_empty() { Ok(()) } else { restore(doc, &moved) }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/resources/edit/tests.rs"]
mod tests;

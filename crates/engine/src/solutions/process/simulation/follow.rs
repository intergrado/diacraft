//! What becomes of the values of a drawing's simulation when its shapes, its pages and its resources change, in every scenario.
//!
//! Each change is made in the edit it belongs to, beside what the links to data do then, so one Undo takes both back. In a drawing without a simulation it costs one look, and where no entry
//! names what changed, a look at the name of each. Data that is not read is left as it is.

use std::collections::{BTreeSet, HashMap};

use diacraft_bpsim::{Fate, Key, Name, Simulation};
use diacraft_doc::Document;

use super::held::{Held, named, put};
use super::takes::Takes;
use super::there::There;
use super::words;
use crate::draw::Problem;
use crate::solutions::process::graph::ProcessGraph;

/// The shapes `gone` of page `page` are taken out: what they have goes.
pub(crate) fn forget_shapes(doc: &mut Document, page: u32, gone: &BTreeSet<u32>) -> Result<(), Problem> {
    follow(doc, |key| match shape_of(key) {
        Some((on, id)) if on == page && gone.contains(&id) => Fate::Drop,
        _ => Fate::Keep,
    })
}

/// The shapes of page `page` that `map` holds have another number each: what they have goes with them, whatever they are now.
pub(crate) fn renumber_shapes(doc: &mut Document, page: u32, map: &HashMap<u32, u32>) -> Result<(), Problem> {
    follow(doc, |key| match shape_of(key).filter(|(on, _)| *on == page).and_then(|(_, id)| map.get(&id)) {
        Some(now) => Fate::To(vec![of_shape(key, page, *now)]),
        None => Fate::Keep,
    })
}

/// Change Shape has made shapes of page `page` anew, `renumbered` as the number each had in `before` and has now. The values that the old kind takes and the new one does not go, in every
/// scenario that holds no results. What stands in a sub-process does not count, so a task that becomes one keeps its time.
pub(crate) fn drop_untaken(doc: &mut Document, before: &Document, page: u32, renumbered: &[(u32, u32)]) -> Result<(), Problem> {
    let held = holding(doc, page, renumbered);
    if held.is_empty() {
        return Ok(());
    }
    // A page too large to be read as a process keeps what it has.
    let (Held::Data(mut simulation), Some(old), Some(new)) = (Held::of(doc), kinds(before, page), kinds(doc, page)) else { return Ok(()) };
    let scenarios: Vec<String> = simulation.scenarios().iter().filter(|head| head.output_of.is_none()).map(|head| head.id.clone()).collect();
    let mut changed = false;
    for (was, now) in held {
        let (had, has) = (old.get(&was).copied().unwrap_or_default(), new.get(&now).copied().unwrap_or_default());
        let key = Key::Shape { page, id: now }.to_string();
        for scenario in &scenarios {
            for name in had.names().filter(|name| !has.has(*name)) {
                let done = match name {
                    Name::Needs => simulation.set_needs(scenario, (page, now), None, &[]),
                    _ => simulation.clear(scenario, &key, name),
                };
                changed |= done.map_err(|problem| Problem::failed(words::refusal(problem)))?;
            }
        }
    }
    if changed {
        put(doc, simulation)?;
    }
    Ok(())
}

/// Those of `renumbered` whose shape, by its new number, has an entry of its own or of a role.
fn holding(doc: &Document, page: u32, renumbered: &[(u32, u32)]) -> BTreeSet<(u32, u32)> {
    let keys: HashMap<String, (u32, u32)> =
        renumbered.iter().filter(|(was, now)| was != now).map(|pair| (Key::Shape { page, id: pair.1 }.to_string(), *pair)).collect();
    // A role's name is its shape's with the resource after it.
    named(doc).filter_map(|element| keys.get(element).or_else(|| keys.get(element.rsplit_once('.')?.0)).copied()).collect()
}

/// What each element and flow of page `page` takes by its kind.
fn kinds(doc: &Document, page: u32) -> Option<HashMap<u32, Takes>> {
    let graph = ProcessGraph::read(doc, page).ok()?;
    let mut found: HashMap<u32, Takes> = graph.elements.iter().map(|element| (element.shape, Takes::of_kind(element.kind))).collect();
    found.extend(graph.flows.iter().map(|flow| (flow.shape, Takes::of_flow(flow))));
    Some(found)
}

/// Shapes of page `from` have copies on page `to`: for each time they were copied, `copies` says the number of the copy of each. A copy has what its shape has, after all that the scenario
/// holds, those of the first time first.
///
/// # Errors
/// The simulation would be too large to be read again. The copy is then not made, for its shapes would be without what they should have.
pub(crate) fn copy_shapes(doc: &mut Document, from: u32, to: u32, copies: &[HashMap<u32, u32>]) -> Result<(), Problem> {
    follow(doc, |key| match shape_of(key) {
        Some((on, id)) if on == from => also(copies.iter().filter_map(|ids| ids.get(&id)).map(|copy| of_shape(key, to, *copy)).collect()),
        _ => Fate::Keep,
    })
}

/// Page `page` is taken out with its shapes: what they have goes, and what the page itself has.
pub(crate) fn forget_page(doc: &mut Document, page: u32) -> Result<(), Problem> {
    follow(doc, |key| if page_of(key) == Some(page) { Fate::Drop } else { Fate::Keep })
}

/// Each of `copies` is a page and its copy, whose shapes have the numbers of those they are copies of: they have what those have, and so has the page itself.
///
/// # Errors
/// As [`copy_shapes`].
pub(crate) fn copy_pages(doc: &mut Document, copies: &[(u32, u32)]) -> Result<(), Problem> {
    let copied = |key, to| match shape_of(key) {
        Some((_, id)) => of_shape(key, to, id),
        None => Key::Page(to).to_string(),
    };
    follow(doc, |key| also(copies.iter().filter(|(from, _)| page_of(key) == Some(*from)).map(|(_, to)| copied(key, *to)).collect()))
}

/// The resource `resource` is taken out of the drawing's list: its entry and its roles go, and so does its place in every selection, with a selection that holds no other. → how many entries
/// went or lost it.
pub(crate) fn forget_resource(doc: &mut Document, resource: u32) -> Result<usize, Problem> {
    let Held::Data(mut simulation) = Held::of(doc) else { return Ok(0) };
    let name = Key::Resource(resource).to_string();
    let mut count = 0_usize;
    let gone = |key| matches!(key, Key::Resource(of) | Key::Role { resource: of, .. } if of == resource);
    let entries = |element: &str| {
        let gone = Key::read(element).is_some_and(gone);
        count = count.saturating_add(usize::from(gone));
        if gone { Fate::Drop } else { Fate::Keep }
    };
    let mut changed = rewrite(&mut simulation, entries, same)?;
    // The selections are asked once the roles are gone: one of those is an entry that went, and no other that lost the resource.
    let names = |held: &str| {
        let gone = held == name;
        count = count.saturating_add(usize::from(gone));
        (!gone).then(|| held.to_owned())
    };
    changed |= rewrite(&mut simulation, |_| Fate::Keep, names)?;
    if changed {
        put(doc, simulation)?;
    }
    Ok(count)
}

/// Takes out of `doc`, a drawing just read, the entries whose name is no key, or that of a page, a shape or a resource that is not there: a shape that gets such a number later would
/// have values that nobody gave it. → whether there were any.
pub(crate) fn settle_opened(doc: &mut Document) -> bool {
    if named(doc).next().is_none() {
        return false;
    }
    let there = There::of(doc, named(doc).filter_map(Key::read));
    let is_there = |element: &str| Key::read(element).is_some_and(|key| there.has(key));
    // Nothing is copied and the data is read, so neither step is refused; one that were would leave the drawing as it was read.
    follow_names(doc, |element| if is_there(element) { Fate::Keep } else { Fate::Drop }).unwrap_or(false)
}

/// Does to every entry what `fate` says of the element it names. An entry whose name is no key is nobody's, and stays.
fn follow(doc: &mut Document, fate: impl Fn(Key) -> Fate) -> Result<(), Problem> {
    follow_names(doc, |element| Key::read(element).map_or(Fate::Keep, &fate)).map(|_| ())
}

/// Does to every entry what `fate` says of its name. The simulation is read only when that is something for one of them. → whether that changed anything.
fn follow_names(doc: &mut Document, fate: impl Fn(&str) -> Fate) -> Result<bool, Problem> {
    if !named(doc).any(|element| fate(element) != Fate::Keep) {
        return Ok(false);
    }
    match Held::of(doc) {
        Held::Data(mut simulation) => Ok(rewrite(&mut simulation, fate, same)? && put(doc, simulation)?),
        Held::Absent => Ok(false),
        Held::Unreadable(why) => {
            log::debug!("the simulation does not follow an edit of the drawing: {why}");
            Ok(false)
        }
    }
}

/// [`Simulation::rewrite`], refused in its words.
fn rewrite(simulation: &mut Simulation, entries: impl FnMut(&str) -> Fate, names: impl FnMut(&str) -> Option<String>) -> Result<bool, Problem> {
    simulation.rewrite(entries, names).map_err(|why| Problem::failed(words::refusal(why)))
}

/// A selection names its resources by their own numbers, so it names the same ones wherever its shape goes.
fn same(resource: &str) -> Option<String> {
    Some(resource.to_owned())
}

/// The page and the number of the shape that `key` belongs to.
fn shape_of(key: Key) -> Option<(u32, u32)> {
    match key {
        Key::Shape { page, id } | Key::Role { page, id, .. } => Some((page, id)),
        Key::Page(_) | Key::Resource(_) => None,
    }
}

/// The page that `key` belongs to.
fn page_of(key: Key) -> Option<u32> {
    match key {
        Key::Page(page) | Key::Shape { page, .. } | Key::Role { page, .. } => Some(page),
        Key::Resource(_) => None,
    }
}

/// The name of what `key`, a shape's or that of a role on it, is for the shape `id` of page `page`.
fn of_shape(key: Key, page: u32, id: u32) -> String {
    match key {
        Key::Role { resource, .. } => Key::Role { page, id, resource },
        _ => Key::Shape { page, id },
    }
    .to_string()
}

/// An entry with these copies. One with none is left as it is.
fn also(copies: Vec<String>) -> Fate {
    if copies.is_empty() { Fate::Keep } else { Fate::Also(copies) }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/follow/tests.rs"]
mod tests;

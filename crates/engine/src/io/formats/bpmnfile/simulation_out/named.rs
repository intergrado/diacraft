//! The keys of the copy become the ids of the file. An entry whose element is not in the file goes, and its shape is counted.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_bpsim::{Fate, Key, Problem, Simulation};
use diacraft_doc::Document;

use super::Ids;
use crate::bpmnfile::written::Class;

/// Names each element of `simulation` by its reference in the file, the resources of the selections among them, and notes what is left out.
///
/// # Errors
/// The data would pass a limit.
pub(super) fn in_the_file(doc: &Document, simulation: &mut Simulation, ids: &dyn Ids, notes: &mut Vec<(Class, String)>) -> Result<(), Problem> {
    let mut names = BTreeSet::new();
    for head in simulation.scenarios() {
        names.extend(simulation.elements_of(&head.id).map(str::to_owned));
    }
    let mut references: BTreeMap<String, String> = BTreeMap::new();
    let mut shapes: BTreeMap<String, Vec<(usize, u32, String)>> = BTreeMap::new();
    let mut gone = BTreeSet::new();
    for name in &names {
        // A name that is no key names nothing in the drawing, and could name something else in the file.
        let Some(key) = Key::read(name) else { continue };
        match ids.reference(key) {
            Some(reference) => {
                if let Key::Shape { page, id } = key {
                    let tab = doc.pages.iter().position(|shown| shown.id == page).unwrap_or(usize::MAX);
                    shapes.entry(reference.clone()).or_default().push((tab, id, name.clone()));
                }
                references.insert(name.clone(), reference);
            }
            None => gone.extend(left_out(ids, key)),
        }
    }
    join(simulation, shapes, notes);
    notes.extend(gone.into_iter().map(|(is_written, _, _)| {
        let class = if is_written { Class::SimulationShapesLeftOut } else { Class::SimulationLeftOut };
        (class, String::new())
    }));
    let resource = |name: &str| Key::read(name).filter(|key| matches!(key, Key::Resource(_))).and_then(|key| ids.reference(key));
    let entry = |element: &str| references.get(element).map_or(Fate::Drop, |reference| Fate::To(vec![reference.clone()]));
    simulation.rewrite(entry, resource)?;
    Ok(())
}

/// The shape that the person is told of when the entry of `key` is not in the file: whether its page is, its page and its `ID`.
fn left_out(ids: &dyn Ids, key: Key) -> Option<(bool, u32, Option<u32>)> {
    let (page, shape) = match key {
        Key::Shape { page, id } => (page, Some(id)),
        Key::Page(page) => (page, None),
        // A role of a shape that is in the file asks for a resource that the drawing lacks: the data kept it, and nothing is lost that a run would use.
        Key::Role { page, id, .. } if ids.reference(Key::Shape { page, id }).is_none() => (page, Some(id)),
        Key::Role { .. } | Key::Resource(_) => return None,
    };
    Some((ids.holds_page(page), page, shape))
}

/// Of the shapes that are one element in the file, keeps the values of the first one, by the tabs and then by the `ID`.
fn join(simulation: &mut Simulation, shapes: BTreeMap<String, Vec<(usize, u32, String)>>, notes: &mut Vec<(Class, String)>) {
    for (reference, mut same) in shapes {
        same.sort();
        let Some(((_, _, first), others)) = same.split_first() else { continue };
        let mut differed = false;
        for (_, _, other) in others {
            differed |= simulation.join_entries(first, other);
        }
        if differed {
            notes.push((Class::SimulationTwice, reference));
        }
    }
}

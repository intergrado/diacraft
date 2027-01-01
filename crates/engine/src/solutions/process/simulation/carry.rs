//! The values of a simulation that a cut or a copy takes with its shapes: what goes into the clipboard's shapes format, and what a paste gives the shapes it made.
//!
//! A copy holds the drawing's data as it was, and the rows of the document's sheet that name the resources ([`resource_sheet`]). The values of the shapes are taken out of it where they are
//! needed: for a fragment ([`data_of`]) and for a paste ([`paste`]). **A fragment is hostile**: it is read within the limits of the simulation library, and an entry reaches a shape only
//! through the number its shape had in the copy.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_bpsim::{Key, Simulation};
use diacraft_doc::{Document, RawAttrs, RawElement, RawNode, Section, SectionKey, Sheet, local_name};

use super::held::{Held, empty_for, named, put, refusal};
use crate::draw::Problem;
use crate::error::shown;
use crate::solutions::process::resources::{Kind, List};

/// The child of DiaCraft's data that holds the values, and of that child each resource that the values of a copy name.
const CHILD: &str = "simulation";
const RESOURCE: &str = "resource";

/// What the rows of the document's sheet that hold the list of resources begin with.
const RESOURCE_ROWS: &str = "BpmnResource";

/// What is said of values that cannot be read.
const UNREAD: &str = crate::said!("The simulation values of the copied shapes were left out: they cannot be read.");

/// The values a copy has for some shapes.
enum Values {
    /// None.
    Absent,
    /// Kept as they are: past a limit, or of a newer version.
    Unread,
    /// The scenarios that have an entry for one of the shapes.
    Held(Simulation),
}

/// The resources of the drawing that a copy was made of, by their numbers: the name and the kind.
type Resources = BTreeMap<u32, (String, Kind)>;

/// The rows of the document's sheet of `doc` that hold its resources, for a copy to read their names from; `None` for a drawing with no simulation.
pub(crate) fn resource_sheet(doc: &Document) -> Option<Arc<Sheet>> {
    doc.diacraft_child(CHILD)?;
    let mut rows = Section::clone(doc.sheet.section(&SectionKey::new("User", None))?);
    rows.retain_rows(|row| row.name.as_deref().is_some_and(|name| name.starts_with(RESOURCE_ROWS)));
    let mut sheet = Sheet::default();
    sheet.push_section(Arc::new(rows));
    Some(Arc::new(sheet))
}

/// DiaCraft's data of a fragment of the shapes `shapes`, each the page they were on and their number there, of the drawing `from` of a copy: the element `simulation` with their values and
/// a `resource` for each resource these name; `None` for shapes with none. `foreign` says that the copy was read from another drawing, whose fragment names the resources itself.
pub(crate) fn data_of(from: &Document, shapes: &BTreeSet<(u32, u32)>, foreign: bool) -> Option<Arc<RawElement>> {
    let Values::Held(values) = values_of(from, shapes) else { return None };
    let resources = resources_of(from, foreign);
    let named: Vec<RawNode> =
        values.resources_named().iter().filter_map(|number| Some(RawNode::Element(resource_element(*number, resources.get(number)?)))).collect();
    let mut nodes = values.into_nodes();
    nodes.extend(named);
    let mut holder = Document::empty();
    holder.set_diacraft_child_as_given(CHILD, Some(nodes)).then_some(())?;
    holder.diacraft
}

/// Gives the shapes that a paste put on page `page` of `doc` the values of those they are copies of, in the scenarios of this drawing that have the same names, letter case ignored: `from` is
/// what the copy holds of its drawing, whose shapes were on its page `source`, and `copies` says for each time they were copied the number of each copy. A resource is found by its name too.
/// No scenario and no resource is made; what was left out goes to `notes`.
///
/// # Errors
/// DiaCraft's data is of another version, after its simulation was read.
pub(crate) fn paste(
    doc: &mut Document,
    page: u32,
    from: &Document,
    source: u32,
    foreign: bool,
    copies: &[HashMap<u32, u32>],
    notes: &mut Vec<String>,
) -> Result<(), Problem> {
    let shapes: BTreeSet<(u32, u32)> = copies.iter().flat_map(HashMap::keys).map(|id| (source, *id)).collect();
    let values = match values_of(from, &shapes) {
        Values::Absent => return Ok(()),
        Values::Unread => {
            notes.push(UNREAD.to_owned());
            return Ok(());
        }
        Values::Held(values) => values,
    };
    let mut simulation = match Held::of(doc) {
        Held::Data(simulation) => simulation,
        Held::Absent => empty_for(doc),
        Held::Unreadable(why) => {
            notes.push(format!(crate::said!("The simulation values were left out. {why}"), why = refusal(doc, why).message));
            return Ok(());
        }
    };
    let resources = resources_of(from, foreign);
    let list = List::read(doc);
    let there = |number: u32| resources.get(&number).and_then(|(name, _)| list.named(name)).map(|resource| resource.number);
    let (mut changed, mut left_out) = (false, BTreeSet::new());
    for head in values.scenarios() {
        let wanted = head.name.to_lowercase();
        let held = simulation.scenarios().iter().find(|other| other.output_of.is_none() && other.name.to_lowercase() == wanted);
        let Some(target) = held.map(|other| other.id.clone()) else {
            notes.push(no_scenario(shapes_in(&values, &head.id), &head.name));
            continue;
        };
        for ids in copies {
            let shape = |on: u32, id: u32| ids.get(&id).filter(|_| on == source).map(|now| (page, *now));
            match simulation.take_in(&target, &values, &head.id, &shape, &there) {
                Ok(taken) => {
                    changed |= taken.changed;
                    left_out.extend(taken.left_out);
                }
                Err(why) => notes.push(format!(crate::said!("The simulation values were left out: {why}"), why = why)),
            }
        }
    }
    let lacked: BTreeSet<&str> = left_out.iter().filter_map(|number| resources.get(number)).map(|(name, _)| name.as_str()).collect();
    notes.extend(lacked.into_iter().map(no_resource));
    if changed {
        put(doc, simulation)?;
    }
    Ok(())
}

/// What `from` has for `shapes`. A drawing whose data names none of them costs a look at the name of each entry.
fn values_of(from: &Document, shapes: &BTreeSet<(u32, u32)>) -> Values {
    let is_copied = |element: &str| match Key::read(element) {
        Some(Key::Shape { page, id } | Key::Role { page, id, .. }) => shapes.contains(&(page, id)),
        _ => false,
    };
    if !named(from).any(is_copied) {
        return Values::Absent;
    }
    match Held::of(from) {
        Held::Absent => Values::Absent,
        Held::Unreadable(_) => Values::Unread,
        Held::Data(simulation) => {
            let carried = simulation.of_shapes(shapes, "dc");
            if carried.scenarios().is_empty() { Values::Absent } else { Values::Held(carried) }
        }
    }
}

/// The resources of the drawing of a copy: the list that its sheet holds, or for one read from a fragment the `resource` elements of its data, the first of a number counting.
fn resources_of(from: &Document, foreign: bool) -> Resources {
    if !foreign {
        return List::read(from).items.into_iter().map(|resource| (resource.number, (resource.name, resource.kind))).collect();
    }
    let mut resources = Resources::new();
    let elements = from.diacraft_child(CHILD).into_iter().flat_map(|simulation| simulation.children.iter());
    for element in elements.filter_map(|node| match node {
        RawNode::Element(element) if local_name(&element.name) == RESOURCE => Some(element),
        _ => None,
    }) {
        let number = element.attrs.get("n").and_then(|n| match Key::read(&format!("r{n}")) {
            Some(Key::Resource(number)) => Some(number),
            _ => None,
        });
        let (Some(number), Some(name)) = (number, element.attrs.get("name")) else { continue };
        let kind = element.attrs.get("kind").and_then(Kind::read).unwrap_or_default();
        resources.entry(number).or_insert_with(|| (name.to_owned(), kind));
    }
    resources
}

/// The `resource` element of the resource `number`.
fn resource_element(number: u32, (name, kind): &(String, Kind)) -> RawElement {
    let number = number.to_string();
    let attrs = RawAttrs::from_pairs([("n", number.as_str()), ("name", name.as_str()), ("kind", kind.word())]);
    RawElement { name: Arc::from(format!("dc:{RESOURCE}")), attrs, children: Vec::new() }
}

/// How many shapes the scenario `id` of `values` has entries for.
fn shapes_in(values: &Simulation, id: &str) -> usize {
    let shape = |element: &str| match Key::read(element) {
        Some(Key::Shape { page, id } | Key::Role { page, id, .. }) => Some((page, id)),
        _ => None,
    };
    values.elements_of(id).filter_map(shape).collect::<BTreeSet<_>>().len()
}

fn no_scenario(shapes: usize, name: &str) -> String {
    crate::counted!(
        shapes,
        "The simulation values of {n} shape were left out: this drawing has no scenario named {name}.",
        "The simulation values of {n} shapes were left out: this drawing has no scenario named {name}.",
        name = shown(name)
    )
}

fn no_resource(name: &str) -> String {
    let name = shown(name);
    format!(crate::said!("The need for {name} was left out: this drawing has no resource named {name}."), name = name)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/carry/tests.rs"]
mod tests;

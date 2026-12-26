//! What the writer makes by itself, so that it is no detail of a file that DiaCraft wrote: the roles of the rows, and what a data association needs at an
//! activity or an event.

use std::collections::HashSet;

use diacraft_container::xml::El;

use super::own_id;
use crate::names::declared;
use crate::write::made_for;

/// The end of the id that the writer gives an input or an output, after the id of its association.
const PORT: &str = "_port";

/// The names of a role by which the writer says in which row it is.
const NAMED: [&str; 4] = ["Accountable", "Consulted", "Informed", "Simulation"];

/// The data associations of an activity or an event, by whose ids the writer calls the inputs and outputs that it makes for them. One that says more than its ends is none of them: what it
/// ends on is kept, for only so is it known later that it still ends there.
pub(super) struct Ports<'a> {
    associations: HashSet<&'a str>,
}

impl<'a> Ports<'a> {
    /// Those of `el`. An event holds its inputs, its outputs and its sets itself, and of them the writer makes all or none.
    pub(super) fn of(el: &'a El) -> Ports<'a> {
        let associations = el.elements().filter(|child| matches!(child.local(), "dataInputAssociation" | "dataOutputAssociation"));
        let ports = Ports { associations: associations.filter(|one| !says_more(one)).filter_map(own_id).collect() };
        let is_port = |child: &&El| is_set(child) || matches!(child.local(), "dataInput" | "dataOutput");
        if el.elements().filter(is_port).all(|child| ports.made(child)) { ports } else { Ports { associations: HashSet::new() } }
    }

    /// Whether `el`, a child of the activity or the event, is what the writer makes for its associations: an input or an output, or a set or an `ioSpecification` of such ones alone.
    pub(super) fn made(&self, el: &El) -> bool {
        match el.local() {
            _ if self.associations.is_empty() => false,
            "dataInput" | "dataOutput" => is_bare(el) && el.elements().next().is_none() && own_id(el).is_some_and(|id| self.has(id)),
            "inputSet" | "outputSet" => is_plain_set(el) && el.elements().all(|named| self.has(named.text().trim())),
            "ioSpecification" => is_bare(el) && el.elements().any(|child| !is_set(child)) && el.elements().all(|child| self.made(child)),
            _ => false,
        }
    }

    /// Whether `id` is one that the writer gives an input or an output of these associations.
    fn has(&self, id: &str) -> bool {
        made_for(id).any(|association| self.associations.contains(association))
    }
}

/// Whether `role` is one that the writer makes for a name in a row: it names a resource, and says no more than which row that is.
pub(super) fn is_own_role(role: &El) -> bool {
    let name = role.attr("name").map(str::trim).unwrap_or_default();
    let is_named = match role.local() {
        "performer" => name == "Responsible",
        "resourceRole" => NAMED.contains(&name),
        _ => return false,
    };
    let mut held = role.elements();
    let is_reference = held.next().is_some_and(|child| child.local() == "resourceRef" && !child.text().trim().is_empty());
    let has_more = role.attrs.iter().any(|(attribute, _)| !matches!(attribute.as_str(), "id" | "name") && declared(attribute).is_none());
    is_named && is_reference && held.next().is_none() && !has_more
}

/// Whether the ends of the data association `el` are as the writer says them: one source, and at the activity the input or the output that it makes for this very association.
pub(super) fn has_own_ends(el: &El) -> bool {
    let port = end_of(el);
    let is_port = |named: &El| own_id(el).is_some_and(|id| is_made_id(named.text().trim(), id, PORT));
    el.children_named("sourceRef").count() == 1 && el.children_named(port).all(is_port)
}

/// The name of the end that the data association `el` has at its activity or event.
fn end_of(el: &El) -> &'static str {
    if el.local() == "dataInputAssociation" { "targetRef" } else { "sourceRef" }
}

/// Whether the data association `el` says more than which two things it joins: what becomes of the data on its way, or a further source.
pub(super) fn says_more(el: &El) -> bool {
    el.children_named("sourceRef").count() > 1 || el.elements().any(|child| matches!(child.local(), "transformation" | "assignment"))
}

/// The input or the output that the data association `el` ends on at its activity or event, by its id.
pub(super) fn port_of(el: &El) -> Option<String> {
    el.children_named(end_of(el)).next().map(|named| named.text().trim().to_owned())
}

/// Whether `id` is `base` with `end` after it, and perhaps the number that tells it from an id that was taken.
pub(super) fn is_made_id(id: &str, base: &str, end: &str) -> bool {
    let rest = id.strip_prefix(base).and_then(|rest| rest.strip_prefix(end));
    rest.is_some_and(|rest| rest.is_empty() || rest.strip_prefix('_').is_some_and(is_number))
}

/// Whether `el` is a set of inputs or outputs that says nothing but which they are.
pub(super) fn is_plain_set(el: &El) -> bool {
    is_set(el) && is_bare(el) && el.elements().all(|named| matches!(named.local(), "dataInputRefs" | "dataOutputRefs") && is_bare(named))
}

fn is_set(el: &El) -> bool {
    matches!(el.local(), "inputSet" | "outputSet")
}

/// Whether `el` has no attribute but an id.
fn is_bare(el: &El) -> bool {
    !el.attrs.iter().any(|(name, _)| name != "id" && declared(name).is_none())
}

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

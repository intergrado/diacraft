//! The check, before the first byte, that every closed reference of the details names an element of the file, and that no id of theirs stands twice.

use std::borrow::Cow;
use std::collections::HashMap;

use diacraft_container::xml::El;

use super::inner::{Around, Leads, Walk, Word, names, word};
use crate::names::declared;
use crate::schema::{Element, Kind, element};
use crate::write::part::Place;
use crate::write::room::{Further, Room};
use crate::write::settings::Visit;
use crate::write::{Ids, Refusal};

/// An element that holds roles, as every activity does.
const ACTIVITY: &str = "task";

/// The elements of a file by their ids, and what the details name.
#[derive(Default)]
struct Named<'a> {
    elements: HashMap<&'a str, &'a str>,
    /// What each closed reference says, what it may lead to, and the name of the attribute or the element that it is.
    asked: Vec<(Cow<'a, str>, Kind, &'a str)>,
}

impl<'a> Named<'a> {
    /// Takes the ids and the references of `further`, which stands on an element that is `element` in the schema.
    fn details(&mut self, further: &'a Further, element: &'static Element, around: &mut Around<'a, '_>) -> Result<(), Refusal> {
        for (name, value) in further.attributes.iter().filter(|(name, _)| !name.contains(':')) {
            let form = element.attribute(name).map(|known| known.form).ok_or_else(no_detail)?;
            let word = word(form, false, Cow::Borrowed(value), around, (None, Some(name))).ok_or_else(no_detail)?;
            self.asked.extend(word.and_then(|word| asked(word, name)));
        }
        self.children(&further.children, element, around)
    }

    /// Takes the ids and the references of `children`, which stand in an element that is `element` in the schema.
    fn children(&mut self, children: &'a [El], element: &'static Element, around: &mut Around<'a, '_>) -> Result<(), Refusal> {
        children.iter().try_for_each(|el| self.child(el, element, around))
    }

    fn child(&mut self, el: &'a El, element: &'static Element, around: &mut Around<'a, '_>) -> Result<(), Refusal> {
        let walk = element.child(el.local()).and_then(|place| Walk::of(el, place, around)).ok_or_else(no_detail)?;
        for inner in &walk.inner {
            if let Some(id) = inner.el.attr("id")
                && self.elements.insert(id, inner.el.local()).is_some()
            {
                return Err(Refusal::Fault("two details have one id".to_owned()));
            }
        }
        for word in walk.words {
            let own = word.inner.and_then(|inner| walk.inner.get(inner)).map_or("", |inner| inner.el.local());
            let name = word.attribute.unwrap_or(own);
            self.asked.extend(asked(word, name));
        }
        Ok(())
    }
}

/// Refuses a file whose details, which `room` holds for the elements `visits`, name an element that is not in it or is of another kind, or give an id twice. A name of something outside is passed
/// over. `target` is the namespace of the file's own elements.
pub(in crate::write) fn check(target: &str, room: &Room, ids: &Ids, visits: &[Visit]) -> Result<(), Refusal> {
    let mut named = Named::default();
    // Where something kept stands in the place of the writer's own, that is not written.
    let is_written = |at: &Place| !room.roles.contains_key(at) && !room.triggers.contains(at) && !room.ports.unwritten.contains(at);
    for visit in visits.iter().filter(|visit| is_written(&visit.at)) {
        if let Some(id) = ids.part(visit.at) {
            named.elements.insert(id, visit.local());
        }
    }
    let mut around = names();
    room.declarations.iter().for_each(|(prefix, uri)| around.bind(prefix, uri));
    let mut open: Vec<(usize, &Further)> = Vec::new();
    for visit in visits {
        while let Some((_, further)) = open.pop_if(|(depth, _)| *depth >= visit.depth) {
            further.attributes.iter().filter_map(|(name, _)| declared(name)).for_each(|prefix| around.unbind(prefix));
        }
        if let (Some(roles), Some(activity)) = (room.roles.get(&visit.at), element(ACTIVITY)) {
            named.children(roles, activity, &mut Around { names: &mut around, target })?;
        }
        let Some(further) = room.further.get(&visit.at) else { continue };
        around.declare(&further.attributes);
        open.push((visit.depth, further));
        if let Some(element) = element(visit.local()) {
            named.details(further, element, &mut Around { names: &mut around, target })?;
        }
    }
    for (says, kind, name) in &named.asked {
        if !named.elements.get(says.as_ref()).is_some_and(|local| kind.is_of(local)) {
            return Err(Refusal::Fault(format!("{name} names nothing")));
        }
    }
    Ok(())
}

/// `word` as something to look for, when it is a closed reference. It is the value of the attribute or the element called `name`.
fn asked<'a>(word: Word<'a>, name: &'a str) -> Option<(Cow<'a, str>, Kind, &'a str)> {
    if let Leads::Closed { kind, .. } = word.leads { Some((word.says, kind, name)) } else { None }
}

fn no_detail() -> Refusal {
    Refusal::Fault("a detail is none that its element may have".to_owned())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/details/check/tests.rs"]
mod tests;

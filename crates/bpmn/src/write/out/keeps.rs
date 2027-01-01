//! What is kept for an element that is being written: the attributes beside the writer's own, and the children that are still to come.

use diacraft_container::xml::El;

use crate::schema::{Content, Element, element, is_role};
use crate::write::room::Further;

/// What is kept for an element that is being written.
pub(super) struct Keeps<'a> {
    /// What the schema says of the element, which has the order of its children.
    element: &'static Element,
    attributes: &'a [(String, String)],
    /// Those of the attributes that were written where the writer has its own of the name.
    placed: Vec<&'a str>,
    /// The children that are still to come, in the order of the schema.
    children: &'a [El],
}

impl<'a> Keeps<'a> {
    /// What `further` has for the element called `name`. `None` for an element that the schema of the model does not know, which has no details.
    pub(super) fn of(name: &str, further: &'a Further) -> Option<Keeps<'a>> {
        let element = element(local(name))?;
        Some(Keeps { element, attributes: &further.attributes, placed: Vec::new(), children: &further.children })
    }

    /// The value of the kept attribute `name`, which is written now, in the place of the writer's own.
    pub(super) fn place_attribute(&mut self, name: &str) -> Option<&'a str> {
        let (name, value) = self.attributes.iter().find(|(kept, _)| kept == name)?;
        self.placed.push(name);
        Some(value)
    }

    /// Whether the attribute `name` was written in the place of the writer's own.
    pub(super) fn is_placed(&self, name: &str) -> bool {
        self.placed.contains(&name)
    }

    /// Whether the children stand beside a text, where each blank counts.
    pub(super) fn is_beside_text(&self) -> bool {
        self.element.content == Content::Texts
    }

    /// The next child, when it stands before the writer's own child `own`, or with none whichever is next. Of children with one name the kept ones stand first, but a message that a shape shows
    /// stands before those that no shape does, and the roles of the rows before those that no row can say.
    pub(super) fn next(&mut self, own: Option<&str>) -> Option<&'a El> {
        let (first, rest) = self.children.split_first()?;
        if let Some(own) = own {
            let is_first = self.element.name != "definitions" && !is_role(local(own));
            let (kept, own) = (self.place(first.local()), self.place(local(own)));
            let is_before = kept < own || kept == own && is_first;
            if !is_before {
                return None;
            }
        }
        self.children = rest;
        Some(first)
    }

    /// The place of the child called `local`. One that the schema of the model does not know is a diagram, which stands before the last place alone, that of the relationships.
    fn place(&self, local: &str) -> usize {
        let last = || self.element.children().count().saturating_sub(1);
        self.element.child(local).map_or_else(last, |(place, _)| place)
    }
}

/// The part of `name` behind its prefix.
fn local(name: &str) -> &str {
    name.split_once(':').map_or(name, |(_, local)| local)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/out/keeps/tests.rs"]
mod tests;

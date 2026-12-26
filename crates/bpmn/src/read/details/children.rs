//! The children of an element that are details, each whole.

use diacraft_container::xml::{El, Node};

use super::super::Reader;
use super::super::roots::global_task;
use super::made::{Ports, has_own_ends, is_own_role, is_plain_set, port_of, says_more};
use super::roots::rank;
use super::{On, own_id};
use crate::error::Error;
use crate::kept::{Detail, Unless};
use crate::names::{Colored, Holder, MODEL, Names, declared, is_foreign};
use crate::schema::Form;
use crate::text::says_something;

/// The type of a text that is one without markup.
const PLAIN: &str = "text/plain";

impl<'a> Reader<'a> {
    /// Adds the children that are details of `on` to `found`, in the order of the file. Of children that may stand once the first is taken.
    pub(super) fn child_details(&mut self, on: &On<'a>, found: &mut Vec<Detail<'a>>) -> Result<(), Error> {
        let (ports, notes) = (Ports::of(on.el), notes_of(on, &mut self.names));
        // The places that a child was taken from and that hold one alone.
        let mut taken = Vec::new();
        self.parts(on.el, |reader, child| {
            let Some((number, place)) = on.element.child(child.local()) else { return Ok(()) };
            let unless = if child.local() == "documentation" {
                notes.filter(|_| says_something(child, &mut reader.names))
            } else {
                reader.unless(on, child, &ports)
            };
            let Some(unless) = unless else { return Ok(()) };
            let detail = if taken.contains(&number) {
                let mut detail = Detail::new(child.local(), unless);
                detail.missed.add(on.id, child.local());
                detail
            } else {
                reader.child_detail(child, place, on.id, unless)?
            };
            if !place.is_many && detail.says.is_some() {
                taken.push(number);
            }
            found.push(detail);
            Ok(())
        })
    }

    /// Whether `child` of `on` is a detail, and what makes it none after all. `None` for one that says nothing, or that the drawing or the writer says by itself.
    fn unless(&mut self, on: &On<'a>, child: &'a El, ports: &Ports<'a>) -> Option<Unless<'a>> {
        let local = child.local();
        let is_detail = on.element.detail_child(local).is_some();
        match local {
            // No reference stands for such a data object and no shape shows it, so nothing in the drawing does.
            "dataObject" if self.is_hidden_object(child) => {}
            "text" if on.element.name == "textAnnotation" => {
                return (is_typed(on.el) && says_something(child, &mut self.names) || has_markup(child)).then_some(Unless::Nothing);
            }
            "script" if on.element.name == "scriptTask" => return has_markup(child).then_some(Unless::Nothing),
            // The root elements are read by themselves.
            _ if on.element.name == "definitions" && rank(local).is_some() => return None,
            _ if !is_detail => return None,
            _ => {}
        }
        if self.is_empty(child) {
            // An input or an output that the writer makes for an event says nothing but its id, and the set that goes with it names it.
            if ports.made(child) {
                return Some(Unless::Made);
            }
            return own_id(child).filter(|id| Form::Id.fits(id)).map(Unless::Unnamed);
        }
        let is_said = match (on.element.name, local) {
            // The simulation takes the data in it, or a note says why not.
            ("definitions", "relationship") => self.raw.kept.simulation.is_in(child),
            ("process", "ioSpecification") => self.is_shown_data(child),
            ("dataInputAssociation" | "dataOutputAssociation", "sourceRef" | "targetRef") => has_own_ends(on.el) && !self.keeps_ends(on.el),
            (name, _) => name != "process" && global_task(name).is_none() && is_own_role(child),
        };
        if is_said {
            return None;
        }
        Some(match local {
            "dataInputAssociation" | "dataOutputAssociation" => Unless::Line(std::ptr::from_ref(child)),
            _ if ports.made(child) => Unless::Made,
            _ => Unless::Nothing,
        })
    }

    /// Counts in silence the details of `el`, called `name` in the table, which has no figure and which nothing holds: a lane of lanes, and a set of lanes in one.
    pub(in crate::read) fn pass_over(&mut self, el: &'a El, name: &str) -> Result<(), Error> {
        let Some(element) = crate::schema::element(name) else { return Ok(()) };
        let says = |(name, value): &&(String, String)| {
            let is_usual = |usual: Option<&str>, form: Form| usual.is_some_and(|usual| form.says_the_same(value, usual));
            !value.trim().is_empty() && element.detail(name).is_some_and(|attribute| !is_usual(attribute.usual, attribute.form))
        };
        let mut count = el.attrs.iter().filter(says).count();
        self.parts(el, |reader, child| {
            let is_detail = element.detail_child(child.local()).is_some() && !reader.is_empty(child);
            count = count.saturating_add(usize::from(is_detail));
            Ok(())
        })?;
        self.raw.passed_over = self.raw.passed_over.saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
        Ok(())
    }

    /// Whether `el` is a data object that no reference and no shape names, so that it is a detail of the process or the sub-process that holds it.
    pub(in crate::read) fn is_hidden_object(&mut self, el: &'a El) -> bool {
        el.local() == "dataObject" && own_id(el).is_none_or(|id| !self.ids.is_shown(id))
    }

    /// Whether `el` says nothing but its id: it has no other attribute, no text and no element. What DiaCraft adds to a file is none of the standard's. Its declarations are in scope.
    pub(super) fn is_empty(&mut self, el: &'a El) -> bool {
        for (name, value) in el.attrs.iter().filter(|(name, value)| name != "id" && declared(name).is_none() && !value.trim().is_empty()) {
            let is_said = match self.names.expand(name, true) {
                Some((uri, local)) if !uri.is_empty() => is_foreign(uri, Holder::Attribute { on: Colored::Nothing, name: local, value }),
                _ => true,
            };
            if is_said {
                return false;
            }
        }
        !el.children.iter().any(|node| match node {
            Node::El(inner) if inner.local() == "extensionElements" && self.space_inside(inner) == MODEL => self.holds_settings(inner),
            Node::El(_) => true,
            Node::Text(text) | Node::CData(text) => !text.trim().is_empty(),
            Node::Comment(_) | Node::Pi { .. } => false,
        })
    }

    /// Whether the extension element `el` holds an element of another program.
    fn holds_settings(&mut self, el: &'a El) -> bool {
        self.names.enter(el);
        let found = el.elements().any(|inner| is_foreign(self.space_inside(inner), Holder::Element));
        self.names.leave(el);
        found
    }

    /// Whether the ends of the data association `el` are kept although they are as the writer says them: what else it says holds only while it has both, and what it ends on is kept too.
    fn keeps_ends(&mut self, el: &El) -> bool {
        says_more(el) && port_of(el).is_some_and(|port| self.ids.element(&port).is_some())
    }

    /// Whether the inputs and outputs in `el`, the `ioSpecification` of a process, are all shown by shapes, and their sets say nothing but which they are.
    fn is_shown_data(&mut self, el: &'a El) -> bool {
        let has_attribute = el.attrs.iter().any(|(name, _)| name != "id" && declared(name).is_none());
        !has_attribute
            && el.elements().all(|child| match child.local() {
                "dataInput" | "dataOutput" => own_id(child).is_some_and(|id| self.ids.is_shown(id)),
                _ => is_plain_set(child),
            })
    }
}

/// What makes the notes of `on` a detail. `None` when the drawing has them: in its one row of plain text, unless that loses something of them, a type of text, markup, or that they are several.
fn notes_of<'a>(on: &On<'a>, names: &mut Names<'a>) -> Option<Unless<'a>> {
    let mut says = |el: &'a El| {
        names.enter(el);
        let says = says_something(el, names);
        names.leave(el);
        says
    };
    let said: Vec<&El> = on.el.elements().filter(|child| child.local() == "documentation" && says(child)).collect();
    let is_rich = said.len() > 1 || said.iter().any(|el| is_typed(el) || has_markup(el));
    match on.element.name {
        _ if is_rich || on.element.detail_child("documentation").is_some() => Some(Unless::Nothing),
        "process" | "collaboration" | "dataInputAssociation" | "dataOutputAssociation" => Some(Unless::Noted),
        _ => None,
    }
}

/// Whether the text of `el` is said to be another than one without markup.
fn is_typed(el: &El) -> bool {
    el.attr("textFormat").map(str::trim).is_some_and(|format| !format.is_empty() && format != PLAIN)
}

/// Whether an element stands among the words of `el`.
fn has_markup(el: &El) -> bool {
    el.elements().next().is_some()
}

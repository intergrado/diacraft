//! The technical details that bytes stand for: most of them by the table of the schema, so that a file takes them, and the rest of any form, among them the elements of a process that no detail
//! may add.

use diacraft_bpmn::model::{NamedRoot, Of, Part, Root, RootRef, Settings};
use diacraft_bpmn::schema::{Child, Content, Element, Form, Holds, element, elements};
use diacraft_container::xml::{El, Node};

use super::super::details::kinds;
use super::entries::Maker;

/// The kinds of the root elements, and one that is none of them.
const ROOTS: [&str; 16] = [
    "message",
    "itemDefinition",
    "interface",
    "error",
    "signal",
    "escalation",
    "endPoint",
    "correlationProperty",
    "timerEventDefinition",
    "messageEventDefinition",
    "linkEventDefinition",
    "compensateEventDefinition",
    "partnerEntity",
    "partnerRole",
    "message",
    "task",
];
/// What an entry says it was read from, those with many details more often.
const WAS: [&str; 24] = [
    "task",
    "serviceTask",
    "userTask",
    "scriptTask",
    "sendTask",
    "receiveTask",
    "businessRuleTask",
    "subProcess",
    "adHocSubProcess",
    "callActivity",
    "globalTask",
    "startEvent",
    "endEvent",
    "boundaryEvent",
    "intermediateThrowEvent",
    "exclusiveGateway",
    "complexGateway",
    "sequenceFlow",
    "messageFlow",
    "participant",
    "dataObject",
    "dataStore",
    "resource",
    "definitions",
];
/// The ids that a reference names and an element has: those of the root elements, some that the things of a file have or get, and some that nothing has.
const IDS: [&str; 16] = [
    "Root0",
    "Root1",
    "Root2",
    "Root0",
    "Root1",
    "Made",
    "Made",
    "Op",
    "T1",
    "T1_di",
    "activity_1_1",
    "activity_1_2",
    "resource_1",
    "none",
    "9 x",
    "",
];
/// What no detail is, with its prefix.
const NO_DETAILS: [&str; 10] = [
    "bpmn:task",
    "bpmn:laneSet",
    "bpmn:sequenceFlow",
    "bpmn:process",
    "bpmn:participant",
    "bpmn:extensionElements",
    "bpmndi:BPMNShape",
    "task",
    "a:one",
    "details",
];
/// The declarations that a child of details brings.
const BROUGHT: [(&str, &str); 4] = [
    ("xmlns:bpmn", "http://www.omg.org/spec/BPMN/20100524/MODEL"),
    ("xmlns:xsi", "http://www.w3.org/2001/XMLSchema-instance"),
    ("xmlns:a", "urn:a"),
    ("xmlns:b", "urn:b"),
];

/// How deep the elements of a detail go.
const DEPTH: u8 = 3;

impl Maker<'_> {
    /// Gives `part` details, what they were read from and what the drawing gave for a name, each of which the bytes may leave out or make up.
    pub(super) fn give_details(&mut self, part: &mut Part) {
        let was = if self.byte() % 16 == 15 { self.text() } else { self.word(&WAS) };
        let kinds: Vec<&Element> = kinds(part.of, Some(&was)).iter().filter_map(|name| element(name)).collect();
        let any = self.byte();
        let kind = kinds.first().copied().filter(|_| any % 8 != 7).or_else(|| elements().get(usize::from(any)));
        part.details = kind.map(|kind| self.details(kind));
        part.was = (self.byte() % 8 != 7).then(|| was.into());
        part.beside = (self.byte() % 4 == 3).then(|| self.text().into());
    }

    /// The details of an element that is `kind`.
    fn details(&mut self, kind: &Element) -> El {
        let mut details = El { name: "details".to_owned(), attrs: BROUGHT.iter().map(owned).collect(), children: Vec::new() };
        for _ in 0..self.byte() % 4 {
            details.attrs.extend(self.attribute(kind));
        }
        for _ in 0..self.byte() % 4 {
            let mut child = self.child(kind, DEPTH);
            if let Node::El(child) = &mut child
                && self.byte() % 16 != 15
            {
                child.attrs.splice(0..0, BROUGHT.iter().map(owned));
            }
            details.children.push(child);
        }
        details
    }

    /// An attribute that `kind` may have, or one of any name.
    fn attribute(&mut self, kind: &Element) -> Option<(String, String)> {
        let how = self.byte();
        if how % 16 == 15 {
            return Some((self.name(), self.text()));
        }
        if how % 16 == 14 {
            return Some(("xsi:type".to_owned(), "bpmn:tExpression".to_owned()));
        }
        let attribute = kind.attributes().nth(usize::from(self.byte()).checked_rem(kind.attributes().count())?)?;
        let value = if how % 16 == 13 { self.text() } else { self.value(attribute.form) };
        Some((attribute.name.to_owned(), value))
    }

    /// Something that may stand in `kind`, or something of any form.
    fn child(&mut self, kind: &Element, depth: u8) -> Node {
        let how = self.byte();
        match how % 16 {
            15 => return self.node(depth),
            14 => return Node::El(El { name: self.word(&NO_DETAILS), attrs: vec![("id".to_owned(), self.word(&IDS))], children: Vec::new() }),
            _ => {}
        }
        let spot = usize::from(self.byte()).checked_rem(kind.children().count()).and_then(|at| kind.children().nth(at));
        let name = spot.and_then(|spot| spot.names.get(usize::from(self.byte()).checked_rem(spot.names.len())?));
        if let (Some(spot), Some(name)) = (spot, name) { Node::El(self.made(name, spot, depth)) } else { Node::Text(self.text()) }
    }

    /// The element `name` at `spot`, with everything that the schema asks of it and some of what it allows.
    fn made(&mut self, name: &str, spot: &Child, depth: u8) -> El {
        let mut el = El { name: format!("bpmn:{name}"), attrs: Vec::new(), children: Vec::new() };
        let (Some(kind), Some(depth)) = (spot.element(name), depth.checked_sub(1)) else {
            let form = if let Holds::Value(form) = spot.holds { form } else { Form::Text };
            el.children.push(Node::Text(self.value(form)));
            return el;
        };
        for attribute in kind.attributes() {
            if attribute.is_required || self.byte() % 4 == 1 {
                el.attrs.push((attribute.name.to_owned(), self.value(attribute.form)));
            }
        }
        if matches!(kind.content, Content::Texts | Content::Words) {
            el.children.push(Node::Text(self.text()));
        }
        for spot in kind.children() {
            if spot.is_required || self.byte() % 8 == 1 {
                let name = spot.names.get(usize::from(self.byte()).checked_rem(spot.names.len()).unwrap_or_default());
                el.children.extend(name.map(|name| Node::El(self.made(name, spot, depth))));
            }
        }
        el
    }

    /// A value of the form `form`.
    fn value(&mut self, form: Form) -> String {
        match form {
            Form::Text | Form::Address => self.text(),
            Form::Yes => self.word(&["true", "false", "1", " 0 "]),
            Form::Whole => self.word(&["0", "1", "2", "-3", "123456789012345678901234567890"]),
            Form::Int => self.word(&["0", "7", "2147483647", "2147483648"]),
            Form::Word(words) => self.word(words),
            Form::Id | Form::Bare(_) => self.word(&IDS),
            Form::Closed(_) | Form::Open(_) => {
                let id = self.word(&IDS);
                if self.byte() % 8 == 7 { format!("a:{id}") } else { id }
            }
        }
    }

    /// The names of root elements that an entry has beside its parts, each of which leads to one of `roots` root elements, to none or to an entry of the drawing.
    pub(super) fn names(&mut self, roots: usize) -> Vec<NamedRoot> {
        let mut names: Vec<NamedRoot> = (0..roots).map(|at| NamedRoot { id: format!("Root{at}").into(), root: RootRef::Place(at) }).collect();
        for _ in 0..self.byte() % 4 {
            let id = if self.byte() % 8 == 7 { "x\" y=\"".to_owned() } else { self.word(&IDS) };
            let root = if self.byte() % 8 == 7 { RootRef::Key(self.text().into()) } else { RootRef::Place(usize::from(self.byte() % 5)) };
            names.push(NamedRoot { id: id.into(), root });
        }
        names
    }

    /// The root element at the place `at` of `roots`. It may name any of them, itself too.
    pub(super) fn root(&mut self, at: usize, roots: usize) -> Root {
        let name = self.word(&ROOTS);
        let spot = element("definitions").and_then(|kind| kind.child(&name));
        let mut el = spot
            .map_or_else(|| El { name: format!("bpmn:{name}"), attrs: Vec::new(), children: Vec::new() }, |(_, spot)| self.made(&name, spot, DEPTH));
        el.attrs.retain(|(name, _)| name != "id");
        el.attrs.splice(0..0, BROUGHT.iter().map(owned));
        let id = if self.byte() % 8 == 7 { self.word(&IDS) } else { format!("Root{at}") };
        el.attrs.push(("id".to_owned(), id.clone()));
        if let Some(Node::El(operation)) = el.children.iter_mut().find(|child| matches!(child, Node::El(el) if el.is("operation"))) {
            operation.attrs.retain(|(name, _)| name != "id");
            operation.attrs.push(("id".to_owned(), "Op".to_owned()));
        }
        let details = El { name: "details".to_owned(), attrs: Vec::new(), children: vec![Node::El(el)] };
        let mut parts = vec![Part { details: Some(details), ..Part::new(Of::Root) }];
        if self.byte() % 16 == 15 {
            parts.push(self.part());
        }
        Root { id: id.into(), settings: Settings { parts, names: self.names(roots) }, is_of_document: self.byte() % 2 == 1 }
    }
}

fn owned((name, says): &(&str, &str)) -> (String, String) {
    ((*name).to_owned(), (*says).to_owned())
}

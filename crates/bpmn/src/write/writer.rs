//! The writer of a file: what every element of it is written with.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::{El, Node};

use super::contents::{Contents, Met};
use super::model::{Common, File, Key};
use super::out::Out;
use super::part::{Part, Place, has_id};
use super::room::{Further, Room};
use super::says::Says;
use super::{Ids, Refusal};

/// The writer of a file. The functions for each group of elements are in the file of the group.
pub(super) struct Writer<'a> {
    pub(super) out: Out<'a>,
    pub(super) file: &'a File,
    pub(super) contents: &'a Contents<'a>,
    ids: &'a Ids,
    room: &'a Room,
    /// The sequence flows at each flow node, in the order of the file.
    ends: HashMap<Key, Ends>,
    /// The elements in whose place a kept role stands and that the simulation names.
    named: HashSet<Place>,
}

/// The sequence flows at a flow node.
#[derive(Default)]
struct Ends {
    incoming: Vec<Key>,
    outgoing: Vec<Key>,
}

impl<'a> Writer<'a> {
    pub(super) fn new(file: &'a File, ids: &'a Ids, contents: &'a Contents<'a>, room: &'a Room) -> Writer<'a> {
        let mut ends: HashMap<Key, Ends> = HashMap::new();
        for met in &contents.met {
            if let Met::Flow(flow) = met {
                ends.entry(flow.target).or_default().incoming.push(flow.common.key);
                ends.entry(flow.source).or_default().outgoing.push(flow.common.key);
            }
        }
        Writer { out: Out::new(), file, contents, ids, room, ends, named: HashSet::new() }
    }

    /// Writes an element: its id, the attributes that `attributes` gives and those that are kept for it, and then what `content` gives.
    pub(super) fn element(&mut self, name: &'static str, at: Place, attributes: impl FnOnce(&mut Self), content: impl FnOnce(&mut Self)) {
        self.out.begin(name);
        self.meet(at);
        self.id(at);
        attributes(self);
        self.further_attributes(at);
        content(self);
        self.out.end();
    }

    /// Writes an element of the model: [`Writer::element`] with its documentation and its extension before `content`.
    pub(super) fn model(
        &mut self,
        name: &'static str,
        at: Place,
        says: Says<'_>,
        attributes: impl FnOnce(&mut Self),
        content: impl FnOnce(&mut Self),
    ) {
        self.element(name, at, attributes, |writer| {
            writer.own_text(at, "bpmn:documentation", says.documentation);
            writer.extension(at, says);
            content(writer);
        });
    }

    /// Notes the element `at`, which was just begun, when the elements are asked for, and has what is kept for it at hand while it is written.
    pub(super) fn meet(&mut self, at: Place) {
        self.out.visit(at);
        if let Some(further) = self.further(at) {
            self.out.keep(further);
        }
    }

    /// Writes the element `name` of the element `at`, which holds `text` alone. One that is kept says the same in another form, and stands there for it.
    pub(super) fn own_text(&mut self, at: Place, name: &'static str, text: &str) {
        if !self.has_kept(at, name) {
            self.out.leaf(name, text);
        }
    }

    /// Whether a child called `name` is kept for the element `at`.
    pub(super) fn has_kept(&self, at: Place, name: &str) -> bool {
        self.further(at).is_some_and(|further| further.children.iter().any(|child| child.name == name))
    }

    /// Notes which of the kept roles that have no id of their own `last` names, which holds the simulation. It names an element by the value of an attribute.
    pub(super) fn note_named(&mut self, last: &El) {
        if self.room.roles.is_empty() {
            return;
        }
        let (mut said, mut open) = (HashSet::new(), vec![last]);
        while let Some(el) = open.pop() {
            said.extend(el.attrs.iter().map(|(_, value)| value.as_str()));
            open.extend(el.elements());
        }
        let is_named = |at: &&Place| self.ids.part(**at).is_some_and(|id| said.contains(id));
        self.named = self.room.roles.keys().filter(is_named).copied().collect();
    }

    /// Writes the kept roles that stand in the place of the element `name` at `at`, which the writer would make for a name in a row. → whether there are any.
    pub(super) fn kept_role(&mut self, at: Place, name: &str) -> bool {
        let Some(kept) = self.room.roles.get(&at) else { return false };
        self.out.kept_children(Some(name));
        let has_id = kept.iter().any(|el| el.attr("id").is_some());
        let mut made = self.ids.part(at).filter(|_| !has_id && self.named.contains(&at));
        for el in kept {
            // The simulation names the first by the id that the writer would give its own.
            if let Some(id) = made.take() {
                let mut el = el.clone();
                el.set_attr("id", id);
                self.out.element(&el);
            } else {
                self.out.element(el);
            }
        }
        true
    }

    /// Whether something kept says the trigger that the definition at `at` is of, so that the writer makes none.
    pub(super) fn is_said(&self, at: Place) -> bool {
        self.room.triggers.contains(&at)
    }

    /// Whether the writer makes the input or the output `port` in its own place.
    pub(super) fn makes(&self, port: Place) -> bool {
        !self.room.ports.unwritten.contains(&port)
    }

    /// Writes the element `name`, whose text names the input or the output `port` that is made for an association, or was in an earlier file.
    pub(super) fn refer_to_port(&mut self, name: &'static str, port: Place) {
        match self.room.ports.earlier.get(&port) {
            Some(id) => self.out.leaf(name, id),
            None => self.refer_in(name, port),
        }
    }

    /// What is kept for the extension of the element `at`, which was begun last. An element that asks has room for it.
    pub(super) fn kept_content(&mut self, at: Place) -> &'a [Node] {
        if let Some(visit) = self.out.visits.as_mut().and_then(|visits| visits.last_mut()) {
            visit.takes_content = true;
        }
        self.further(at).map(|further| further.extension.as_slice()).unwrap_or_default()
    }

    pub(super) fn id(&mut self, at: Place) {
        match self.ids.part(at) {
            Some(id) => self.out.attribute("id", id),
            None if has_id(at.1) => self.out.refuse(Refusal::Fault("an element has no id".to_owned())),
            None => {}
        }
    }

    /// Writes the attributes that are kept for the element `at` and do not stand in the place of the writer's own.
    pub(super) fn further_attributes(&mut self, at: Place) {
        for (name, value) in self.further(at).map(|further| further.attributes.as_slice()).unwrap_or_default() {
            if !self.out.is_placed(name) {
                self.out.further_attribute(name, value);
            }
        }
    }

    /// What is kept for the element `at` beside what the writer makes.
    pub(super) fn further(&self, at: Place) -> Option<&'a Further> {
        self.room.further.get(&at)
    }

    /// Further namespaces of the root.
    pub(super) fn further_declarations(&self) -> &'a [(String, String)] {
        &self.room.declarations
    }

    /// Adds the attribute `name`, which names the element `of`.
    pub(super) fn refer(&mut self, name: &'static str, of: Place) {
        match self.ids.part(of) {
            Some(id) => self.out.attribute(name, id),
            None => self.names_nothing(name),
        }
    }

    /// Writes the element `name`, whose text names the element `of`.
    pub(super) fn refer_in(&mut self, name: &'static str, of: Place) {
        match self.ids.part(of) {
            Some(id) => self.out.leaf(name, id),
            None => self.names_nothing(name),
        }
    }

    /// Ends the writing with the fault that `what`, an attribute or an element, names nothing.
    fn names_nothing(&mut self, what: &str) {
        self.fault(format!("{} names nothing", what.trim_start_matches("bpmn:")));
    }

    pub(super) fn fault(&mut self, what: impl Into<String>) {
        self.out.refuse(Refusal::Fault(what.into()));
    }

    /// Writes what every flow element has after its extension: the categories it is in.
    pub(super) fn categories(&mut self, common: &Common) {
        for category in &common.categories {
            if let Some(at) = self.contents.value(category) {
                self.refer_in("bpmn:categoryValueRef", (Key::Definitions, Part::Value(at)));
            }
        }
    }

    /// Writes what every flow node has after its extension: its categories, and the sequence flows that come in and go out.
    pub(super) fn node_parts(&mut self, common: &Common) {
        self.categories(common);
        let Some(ends) = self.ends.remove(&common.key) else { return };
        for flow in ends.incoming {
            self.refer_in("bpmn:incoming", (flow, Part::Itself));
        }
        for flow in ends.outgoing {
            self.refer_in("bpmn:outgoing", (flow, Part::Itself));
        }
    }

    /// Writes what is kept in an extension, each on a line of its own.
    pub(super) fn kept(&mut self, nodes: &[Node]) {
        for node in nodes {
            match node {
                Node::El(el) => self.out.element(el),
                Node::Comment(text) => self.out.comment(text),
                Node::Text(_) | Node::CData(_) | Node::Pi { .. } => {}
            }
        }
    }
}

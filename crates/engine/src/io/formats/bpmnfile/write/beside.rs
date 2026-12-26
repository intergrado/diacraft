//! What a page has in the file beside its flow nodes, its pools and its lanes: its flows, its data, its messages and its artifacts, each with what holds it.

mod artifacts;
mod data;
mod messages;

use std::collections::HashMap;

use diacraft_bpmn::model::{Condition, Direction, Gateway};
use diacraft_bpmn::write::model::{Artifact, Common, DataFlow, Expression, Key, MessageFlow, Scope, Sequence, Text};
use diacraft_sort::SharedSort as _;

use self::artifacts::{Leader, leaders};
use self::messages::envelopes;
use super::flows::{Becomes, End, Flow, Flows};
use super::homes::Home;
use super::notes::Notes;
use super::page_read::PageRead;
use super::pools::common;
use super::shape_words::{ShapeWords, cut};
use super::stands::Owner;
use crate::bpmnfile::user_rows;
use crate::bpmnfile::written::Class;
use crate::draw::Reader;
use crate::solutions::process::graph::ElementKind;

/// What a page has beside its flow nodes, its pools and its lanes.
#[derive(Default)]
pub(super) struct Beside {
    /// The data, the sequence flows and the artifacts of each process and sub-process. The lanes and the nodes of these are none.
    pub(super) scopes: HashMap<Owner, Scope>,
    /// What each flow node has of the flows, by its place in `ProcessGraph::elements`.
    pub(super) nodes: HashMap<usize, OfNode>,
    /// The message flows, which stand in the collaboration.
    pub(super) flows: Vec<MessageFlow>,
    /// The artifacts of the collaboration.
    pub(super) artifacts: Vec<Artifact>,
    pub(super) messages: Vec<Common>,
}

/// What a flow node has of the flows that it joins.
#[derive(Default)]
pub(super) struct OfNode {
    /// The flow taken when no other is.
    pub(super) default: Option<Key>,
    pub(super) inputs: Vec<DataFlow>,
    pub(super) outputs: Vec<DataFlow>,
}

/// Gathers it from one page.
struct Gathering<'g, 'p, 'd> {
    reader: &'p Reader<'d>,
    read: &'p PageRead<'d>,
    flows: &'g Flows<'p, 'd>,
    /// The page among those asked for.
    sheet: usize,
    notes: &'g mut Notes,
    beside: Beside,
    /// The artifacts, each with what holds it and its place in the drawing order.
    artifacts: Vec<(Home, usize, Artifact)>,
}

impl Gathering<'_, '_, '_> {
    /// Takes the data, the messages, the text annotations and the groups of the page.
    fn elements(&mut self) {
        let (reader, read) = (self.reader, self.read);
        for (at, element) in read.graph.elements.iter().enumerate() {
            let (Some(owner), Some(on_page)) = (self.flows.homes.element(at), read.at(element.shape)) else { continue };
            let words = ShapeWords::new(reader, on_page);
            let key = Key::Shape { page: read.on.id, shape: element.shape };
            let place = (self.sheet, read.place(element.shape).unwrap_or(0));
            let notes = &mut *self.notes;
            let mut note = |class: Class, case: String| notes.add(place, class, case);
            let made = match element.kind {
                ElementKind::Data => {
                    let made = data::object(reader, &words, key, self.flows.homes.is_process(owner), &mut note);
                    self.beside.scopes.entry(owner).or_default().data.push(made);
                    continue;
                }
                ElementKind::Store => {
                    self.beside.scopes.entry(owner).or_default().data.push(data::store(reader, &words, key, &mut note));
                    continue;
                }
                ElementKind::Message => {
                    let name = cut(&words.name(), || note(Class::TextCut, words.case()));
                    self.beside.messages.push(common(key, name));
                    continue;
                }
                ElementKind::Annotation => artifacts::annotation(&words, key, || note(Class::TextCut, words.case())),
                ElementKind::Group => artifacts::group(&words, key, || note(Class::TextCut, words.case())),
                _ => continue,
            };
            self.artifacts.push((Home::In(owner), place.1, made));
        }
    }

    /// Takes the association that stands for each leader. It has no direction.
    fn leaders(&mut self, leaders: &[Leader]) {
        for leader in leaders {
            let from = End::Element(leader.annotation);
            let (Some(Key::Shape { page, shape }), Some(to)) = (self.flows.key(from), self.flows.key(leader.to)) else { continue };
            let home = self.flows.homes.of_association(self.flows.home(from), self.flows.home(leader.to));
            let made = artifacts::association(Key::Leader { page, shape }, Key::Shape { page, shape }, to, Direction::None);
            self.artifacts.push((home, self.read.place(shape).unwrap_or(0), made));
        }
    }

    /// Takes the flow `flow`; `message` is the one whose envelope it shows.
    fn flow(&mut self, flow: &Flow, message: Option<Key>) {
        let key = Key::Shape { page: self.read.on.id, shape: flow.shape };
        let (Some(source), Some(target)) = (self.flows.key(flow.from), self.flows.key(flow.to)) else { return };
        // What an association says stands on its edge, for it has no name in BPMN.
        let line = |data: Key, is_half: bool| DataFlow { common: common(key, Text::default()), data, is_half };
        match (flow.becomes, flow.from, flow.to) {
            (Becomes::Sequence(condition), End::Element(from), _) => {
                let Home::In(owner) = flow.home else { return };
                let sequence = self.sequence(flow, from, condition, (source, target));
                self.beside.scopes.entry(owner).or_default().flows.extend(sequence);
            }
            (Becomes::Message, ..) => {
                let name = self.name(flow.shape);
                self.beside.flows.push(MessageFlow { common: common(key, name), source, target, message });
            }
            (Becomes::Input, _, End::Element(node)) => self.of_node(node).inputs.push(line(source, false)),
            (Becomes::Output, End::Element(node), _) => self.of_node(node).outputs.push(line(target, false)),
            (Becomes::Halves { source: from, target: to }, one, _) => {
                let data = if matches!(one, End::Element(_)) { source } else { target };
                self.of_node(from).outputs.push(line(data, true));
                self.of_node(to).inputs.push(line(data, true));
            }
            (Becomes::Association(direction), ..) => {
                let place = self.read.place(flow.shape).unwrap_or(0);
                self.artifacts.push((flow.home, place, artifacts::association(key, source, target, direction)));
            }
            // A sequence flow and a data association join steps and data alone.
            (Becomes::Sequence(_) | Becomes::Input | Becomes::Output, ..) => {}
        }
    }

    /// The sequence flow `flow`, which leaves the step `from` and whose row says `said`. The first default flow of a step is its default, and any other is a plain flow.
    fn sequence(&mut self, flow: &Flow, from: usize, said: Condition, (source, target): (Key, Key)) -> Option<Sequence> {
        let on_page = self.read.at(flow.shape)?;
        let key = Key::Shape { page: self.read.on.id, shape: flow.shape };
        let kind = self.read.graph.elements.get(from)?.kind;
        let place = (self.sheet, self.read.place(flow.shape).unwrap_or(0));
        let mut said = said;
        if said == Condition::Default {
            let node = self.of_node(from);
            if may_have_default(kind) && node.default.is_none() {
                node.default = Some(key);
            } else {
                self.notes.add(place, Class::DefaultDropped, self.flows.case_of(flow.shape));
                said = Condition::None;
            }
        }
        let words = ShapeWords::new(self.reader, on_page);
        let mut common = common(key, self.name(flow.shape));
        common.categories = words.categories(|| self.notes.add(place, Class::TextCut, words.case()));
        // A flow that leaves a gateway shows no condition, so that its row says none though the flow keeps one. Elsewhere such a row says that a person took the condition away.
        let is_kept = said != Condition::None || matches!(kind, ElementKind::Gateway { .. });
        let kept = if is_kept { user_rows::condition(self.reader, words.sheet()) } else { None };
        let condition = match kept {
            Some((text, language)) => {
                let text = cut(&text, || self.notes.add(place, Class::TextCut, words.case()));
                Some(Expression { text, language: Text::from(language) })
            }
            None => (said == Condition::Expression).then(Expression::default),
        };
        Some(Sequence { common, source, target, condition })
    }

    /// The text that the connector `shape` shows.
    fn name(&mut self, shape: u32) -> Text {
        let Some(on_page) = self.read.at(shape) else { return Text::default() };
        let words = ShapeWords::new(self.reader, on_page);
        let place = (self.sheet, self.read.place(shape).unwrap_or(0));
        cut(&words.name(), || self.notes.add(place, Class::TextCut, words.case()))
    }

    fn of_node(&mut self, at: usize) -> &mut OfNode {
        self.beside.nodes.entry(at).or_default()
    }

    /// Puts each artifact where it stands, in drawing order.
    fn finish(self) -> Beside {
        let Gathering { mut beside, mut artifacts, .. } = self;
        artifacts.shared_sort_by_key(|(_, place, _)| *place);
        for (home, _, artifact) in artifacts {
            match home {
                Home::In(owner) => beside.scopes.entry(owner).or_default().artifacts.push(artifact),
                Home::Between | Home::Root => beside.artifacts.push(artifact),
            }
        }
        beside
    }
}

/// What the page `read`, which is the page `sheet` of those asked for, has beside its flow nodes, its pools and its lanes. `flows` are its flows.
pub(super) fn gather<'p, 'd>(reader: &'p Reader<'d>, read: &'p PageRead<'d>, flows: &Flows<'p, 'd>, sheet: usize, notes: &mut Notes) -> Beside {
    let leaders = leaders(reader, read, flows);
    let envelopes = envelopes(reader, read, flows, &leaders);
    let mut gathering = Gathering { reader, read, flows, sheet, notes, beside: Beside::default(), artifacts: Vec::new() };
    gathering.elements();
    gathering.leaders(&leaders);
    for (at, flow) in flows.made() {
        gathering.flow(flow, envelopes.get(&at).copied());
    }
    gathering.finish()
}

/// Whether BPMN gives an element of the kind `kind` a default flow: an activity, and a gateway that chooses by conditions.
fn may_have_default(kind: ElementKind) -> bool {
    match kind {
        ElementKind::Gateway { gateway, .. } => matches!(gateway, Gateway::Exclusive | Gateway::Inclusive | Gateway::Complex),
        kind => kind.is_activity(),
    }
}

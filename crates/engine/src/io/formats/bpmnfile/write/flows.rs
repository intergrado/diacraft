//! Which flow of the file each connector of a page is: its kind, its two ends and what holds it. A connector that the file cannot hold is none, and
//! one that BPMN forbids but the file can hold is one.

use std::collections::{HashMap, HashSet, VecDeque};

use diacraft_bpmn::model::{Condition, Direction, LinkKind, Position};
use diacraft_bpmn::write::model::Key;
use diacraft_sort::SharedSort as _;

use super::associations::{Said, Side, goes_along, said};
use super::homes::{Home, Homes};
use super::left_out::Look;
use super::notes::Notes;
use super::page_read::PageRead;
use super::pools::Pools;
use super::shape_words::ShapeWords;
use super::stands::{Owner, attached_to};
use super::things::{Thing, Things};
use super::wires::{Wire, wires};
use crate::bpmnfile::written::Class;
use crate::draw::Reader;
use crate::solutions::process::graph::ElementKind;
use crate::solutions::process::may_join::{FlowKind, Joined, may_join};

/// The connectors of one page and what each is in the file.
pub(super) struct Flows<'p, 'd> {
    reader: &'p Reader<'d>,
    read: &'p PageRead<'d>,
    things: &'p Things,
    pub(super) homes: Homes<'p>,
    /// Whether each pool of the graph is a participant.
    participants: Vec<bool>,
    /// What holds each lane that the file has and a reader draws, by its shape.
    lanes: HashMap<u32, Owner>,
    /// The pool that lists each lane of the graph, by the lane's shape.
    listed: HashMap<u32, usize>,
    wires: Vec<Wire>,
    /// The place of each connector in `wires`, by its shape.
    places: HashMap<u32, usize>,
    /// What each connector is in the file, `None` for one that is not in it.
    made: Vec<Option<Flow>>,
}

/// A flow of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Flow {
    /// The connector that it is.
    pub(super) shape: u32,
    pub(super) becomes: Becomes,
    pub(super) from: End,
    pub(super) to: End,
    pub(super) home: Home,
}

/// What a connector becomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Becomes {
    Sequence(Condition),
    Message,
    Association(Direction),
    /// A data association into its target.
    Input,
    /// A data association out of its source.
    Output,
    /// The two data associations of data on a sequence flow, out of `source` and into `target`, by their places in `ProcessGraph::elements`.
    Halves {
        source: usize,
        target: usize,
    },
}

/// What an end of a flow is at in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    /// An element that is no pool and no lane, in `ProcessGraph::elements`.
    Element(usize),
    /// A participant, in `ProcessGraph::pools`.
    Pool(usize),
    /// A lane, by its shape.
    Lane(u32),
    /// Another flow of the page, by its place among the connectors.
    Flow(usize),
}

impl<'p, 'd> Flows<'p, 'd> {
    /// The flows of the page `read`, whose pools are `pools`.
    pub(super) fn of(reader: &'p Reader<'d>, read: &'p PageRead<'d>, pools: &Pools<'_, '_>, (things, look): (&'p Things, &Look)) -> Flows<'p, 'd> {
        let wires = wires(reader, read, things, look);
        let mut listed = HashMap::new();
        for (at, pool) in read.graph.pools.iter().enumerate() {
            for lane in pool.lanes.iter().filter_map(|lane| read.graph.lanes.get(*lane)) {
                listed.entry(lane.shape).or_insert(at);
            }
        }
        let participants: Vec<bool> = (0..read.graph.pools.len()).map(|pool| pools.is_participant(pool)).collect();
        let mut flows = Flows {
            reader,
            read,
            things,
            homes: Homes::new(&read.stands, pools.is_embedded(), participants.contains(&true)),
            participants,
            lanes: pools.lanes_drawn(),
            listed,
            places: wires.iter().enumerate().map(|(at, wire)| (wire.shape, at)).collect(),
            made: vec![None; wires.len()],
            wires,
        };
        flows.join_steps();
        flows.settle_data();
        flows.associate();
        flows
    }

    /// The flows in drawing order, each with its place among the connectors of the page.
    pub(super) fn made(&self) -> impl Iterator<Item = (usize, &Flow)> {
        self.made.iter().enumerate().filter_map(|(at, flow)| Some((at, flow.as_ref()?)))
    }

    /// The plain lines that are flows of the file, by their shapes.
    pub(super) fn lines(&self) -> HashSet<u32> {
        self.wires.iter().zip(&self.made).filter(|(wire, made)| wire.is_line && made.is_some()).map(|(wire, _)| wire.shape).collect()
    }

    /// The key of what `end` is at.
    pub(super) fn key(&self, end: End) -> Option<Key> {
        let graph = &self.read.graph;
        let shape = match end {
            End::Element(at) => graph.elements.get(at)?.shape,
            End::Pool(at) => graph.pools.get(at)?.shape,
            End::Lane(shape) => shape,
            End::Flow(at) => self.wires.get(at)?.shape,
        };
        Some(Key::Shape { page: self.read.on.id, shape })
    }

    /// What the shape `shape` is at as the end of an association: anything that the file has, a flow of its own among them. A lane that is not written stands for its pool.
    pub(super) fn joined(&self, shape: u32) -> Option<End> {
        let pool = |at: usize| (self.participants.get(at) == Some(&true)).then_some(End::Pool(at));
        match self.things.at(self.read, shape) {
            Some(Thing::Element(at)) => self.in_file(at).map(End::Element),
            Some(Thing::Pool(at)) => pool(at),
            Some(Thing::Lane(lane)) if self.lanes.contains_key(&lane) => Some(End::Lane(lane)),
            Some(Thing::Lane(lane)) if !self.read.is_hidden(lane) => self.listed.get(&lane).copied().and_then(pool),
            Some(Thing::Lane(_)) => None,
            // The two associations of data on a flow have ids of their own, and the line that stands for them has none.
            Some(Thing::Flow(_)) | None => self.wire_at(shape).filter(|at| self.is_named(*at)).map(End::Flow),
        }
    }

    /// Where the thing at `end` stands.
    pub(super) fn home(&self, end: End) -> Home {
        match end {
            End::Element(at) if self.kind(at) == Some(ElementKind::Message) => Home::Root,
            End::Element(at) => self.homes.element(at).map_or(Home::Root, Home::In),
            End::Pool(_) => Home::Between,
            End::Lane(shape) => self.lanes.get(&shape).copied().map_or(Home::Between, Home::In),
            End::Flow(at) => self.flow(at).map_or(Home::Between, |flow| flow.home),
        }
    }

    /// The place of the message flow that the shape `shape` is, among the connectors of the page.
    pub(super) fn message_flow(&self, shape: u32) -> Option<usize> {
        self.places.get(&shape).copied().filter(|at| self.flow(*at).is_some_and(|flow| flow.becomes == Becomes::Message))
    }

    /// Notes what the file leaves out of the connectors, what it takes for a flow, and what of it BPMN forbids. `sheet` is the page among those asked for.
    pub(super) fn tell(&self, sheet: usize, notes: &mut Notes) {
        // Whether BPMN allows a flow does not depend on which one it is, so it is asked once for all flows of a kind between the same two.
        let mut forbidden: HashMap<(bool, Option<usize>, Option<usize>), bool> = HashMap::new();
        for (wire, made) in self.wires.iter().zip(&self.made) {
            let place = (sheet, self.read.place(wire.shape).unwrap_or(0));
            let class = match made {
                // A line that is no flow is a shape like any.
                None if wire.is_line => continue,
                None if self.read.is_hidden(wire.shape) => Class::HiddenLeftOut,
                None => Class::FlowsLeftOut,
                Some(_) if wire.is_line => Class::LinesAsFlows,
                Some(flow) => {
                    let Some((kind, ends)) = self.asked(wire, flow) else { continue };
                    let is_message = kind == FlowKind::Message;
                    let of = |end: Joined| if let Joined::Element(at) = end { Some(at) } else { None };
                    let ask = || may_join(&self.read.graph, kind, ends.0, ends.1, Some(wire.shape)).is_err();
                    if !*forbidden.entry((is_message, of(ends.0), of(ends.1))).or_insert_with(ask) {
                        continue;
                    }
                    Class::FlowsForbidden
                }
            };
            notes.add(place, class, self.case(wire));
        }
    }

    /// What names a connector in the summary: its text on one line, else the names of its ends, else its master's name.
    pub(super) fn case_of(&self, shape: u32) -> String {
        self.places.get(&shape).and_then(|at| self.wires.get(*at)).map(|wire| self.case(wire)).unwrap_or_default()
    }

    fn case(&self, wire: &Wire) -> String {
        let Some(at) = self.read.at(wire.shape) else { return String::new() };
        let words = ShapeWords::new(self.reader, at);
        if !words.name().is_empty() {
            return words.case();
        }
        let ends: Vec<String> = [wire.from, wire.to].into_iter().flatten().filter_map(|end| self.name_at(end)).collect();
        if ends.is_empty() { words.case() } else { ends.join(" to ") }
    }

    /// The name of what the shape `shape` is or is in.
    fn name_at(&self, shape: u32) -> Option<String> {
        let graph = &self.read.graph;
        let named = match self.things.at(self.read, shape) {
            Some(Thing::Element(at)) => graph.elements.get(at)?.shape,
            Some(Thing::Pool(at)) => graph.pools.get(at)?.shape,
            Some(Thing::Lane(of) | Thing::Flow(of)) => of,
            None => shape,
        };
        self.read.at(named).map(|at| ShapeWords::new(self.reader, at).case())
    }

    /// The kind of flow and the two ends that BPMN is asked about for the flow `flow`, which is the connector `wire`. A pool that is no element has no rule.
    fn asked(&self, wire: &Wire, flow: &Flow) -> Option<(FlowKind, (Joined, Joined))> {
        let element = |at: Option<usize>| at.map_or(Joined::Plain, Joined::Element);
        match flow.becomes {
            // The rules know the two sides of an event on the edge of a sub-process, so they are asked about the shapes that the line is drawn between.
            Becomes::Sequence(_) => Some((FlowKind::Sequence, (element(self.step(wire.from)), element(self.step(wire.to))))),
            Becomes::Message => {
                let partner = |end: End| match end {
                    End::Element(at) => Joined::Element(at),
                    End::Pool(at) => element(self.things.of_pool(self.read, at)),
                    End::Lane(_) | End::Flow(_) => Joined::Plain,
                };
                Some((FlowKind::Message, (partner(flow.from), partner(flow.to))))
            }
            Becomes::Association(_) | Becomes::Input | Becomes::Output | Becomes::Halves { .. } => None,
        }
    }

    /// Makes the sequence flows and the message flows.
    fn join_steps(&mut self) {
        let made: Vec<Option<Flow>> = self.wires.iter().map(|wire| self.between_steps(wire)).collect();
        if made.iter().flatten().any(|flow| flow.becomes == Becomes::Message) {
            self.homes.have_collaboration();
        }
        self.made = made;
    }

    /// The sequence flow or the message flow that `wire` is.
    fn between_steps(&self, wire: &Wire) -> Option<Flow> {
        if self.read.is_hidden(wire.shape) {
            return None;
        }
        match wire.kind {
            LinkKind::Sequence(condition) => {
                let (from, to) = self.step(wire.from).zip(self.step(wire.to))?;
                let (from, to) = self.over_edges(from, to);
                let home = Home::In(self.homes.of_sequence(from, to)?);
                Some(Flow { shape: wire.shape, becomes: Becomes::Sequence(condition), from: End::Element(from), to: End::Element(to), home })
            }
            LinkKind::Message => {
                let (from, to) = self.partner(wire.from).zip(self.partner(wire.to))?;
                Some(Flow { shape: wire.shape, becomes: Becomes::Message, from, to, home: Home::Between })
            }
            LinkKind::Association(_) | LinkKind::Data => None,
        }
    }

    /// The flow node of the file that the shape `shape` is or is in: what a sequence flow joins.
    fn step(&self, shape: Option<u32>) -> Option<usize> {
        match self.things.at(self.read, shape?)? {
            Thing::Element(at) => self.in_file(at).filter(|at| self.kind(*at).is_some_and(ElementKind::is_flow_object)),
            Thing::Pool(_) | Thing::Lane(_) | Thing::Flow(_) => None,
        }
    }

    /// The participant, the activity or the event that the shape `shape` is or is in: what a message flow joins. A lane stands for its pool.
    fn partner(&self, shape: Option<u32>) -> Option<End> {
        let pool = |at: usize| (self.participants.get(at) == Some(&true)).then_some(End::Pool(at));
        match self.things.at(self.read, shape?)? {
            Thing::Element(at) => {
                let takes = |kind: ElementKind| kind.is_flow_object() && !matches!(kind, ElementKind::Gateway { .. });
                self.in_file(at).filter(|at| self.kind(*at).is_some_and(takes)).map(End::Element)
            }
            Thing::Pool(at) => pool(at),
            Thing::Lane(lane) => self.listed.get(&lane).copied().and_then(pool),
            Thing::Flow(_) => None,
        }
    }

    /// The ends that the file gives a sequence flow from the step `from` to the step `to`. A start event on the edge of a sub-process has no flow coming in and an end event there none going
    /// out, so that the sub-process is the end of a flow between the event and something outside.
    fn over_edges(&self, from: usize, to: usize) -> (usize, usize) {
        let inside = |at: usize, position: fn(Position) -> bool, other: usize| {
            let Some(ElementKind::Event { position: own, .. }) = self.kind(at) else { return None };
            let sub_process = self.read.graph.on_edge_of(at).filter(|_| position(own))?;
            let (event, other) = self.homes.element(at).zip(self.homes.element(other))?;
            (event == Owner::Inside(sub_process) && !self.homes.is_in(other, sub_process)).then_some(sub_process)
        };
        let is_start = |position: Position| matches!(position, Position::Start | Position::StartNonInterrupting);
        let is_end = |position: Position| position == Position::End;
        (inside(from, is_end, to).unwrap_or(from), inside(to, is_start, from).unwrap_or(to))
    }

    /// Puts each data element that stands in no pool in the process of the first step in drawing order that a drawn association joins it to.
    fn settle_data(&mut self) {
        let element = |shape: Option<u32>| match self.things.at(self.read, shape?)? {
            Thing::Element(at) => self.in_file(at),
            Thing::Pool(_) | Thing::Lane(_) | Thing::Flow(_) => None,
        };
        let is_data = |at: usize| matches!(self.kind(at), Some(ElementKind::Data | ElementKind::Store));
        let is_step = |at: usize| self.kind(at).is_some_and(ElementKind::is_flow_object);
        let mut joined: Vec<(usize, usize)> = Vec::new();
        for wire in self.wires.iter().filter(|wire| matches!(wire.kind, LinkKind::Association(_)) && !self.read.is_hidden(wire.shape)) {
            let Some((from, to)) = element(wire.from).zip(element(wire.to)) else { continue };
            joined.extend([(from, to), (to, from)].into_iter().filter(|(data, step)| is_data(*data) && is_step(*step)));
        }
        joined.shared_sort_by_key(|(_, step)| *step);
        for (data, step) in joined {
            self.homes.move_data(data, step);
        }
    }

    /// Makes the associations. One may end on another, which is then made first. Of those that end on each other in a ring none is made, for none can be the first.
    fn associate(&mut self) {
        // For each association how many of its ends are on associations that are not made yet, and for each of those the ones that wait for it.
        let mut missing = vec![0_usize; self.wires.len()];
        let mut waiting: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut ready = VecDeque::new();
        for (at, wire) in self.wires.iter().enumerate().filter(|(_, wire)| matches!(wire.kind, LinkKind::Association(_))) {
            let ends = [wire.from, wire.to].into_iter().flatten().filter_map(|shape| self.wire_at(shape));
            let on: Vec<usize> = ends.filter(|on| self.wires.get(*on).is_some_and(|on| matches!(on.kind, LinkKind::Association(_)))).collect();
            if on.is_empty() {
                ready.push_back(at);
            }
            if let Some(missing) = missing.get_mut(at) {
                *missing = on.len();
            }
            for on in on {
                waiting.entry(on).or_default().push(at);
            }
        }
        while let Some(at) = ready.pop_front() {
            let made = self.association(at);
            if let Some(slot) = self.made.get_mut(at) {
                *slot = made;
            }
            for next in waiting.remove(&at).unwrap_or_default() {
                let Some(missing) = missing.get_mut(next) else { continue };
                *missing = missing.saturating_sub(1);
                if *missing == 0 {
                    ready.push_back(next);
                }
            }
        }
    }

    /// The association or the data associations that the connector `at` is.
    fn association(&self, at: usize) -> Option<Flow> {
        let wire = self.wires.get(at).filter(|wire| !self.read.is_hidden(wire.shape))?;
        let LinkKind::Association(direction) = wire.kind else { return None };
        let (from, to) = self.joined(wire.from?).zip(self.joined(wire.to?))?;
        let becomes = match (from, to) {
            (End::Element(data), End::Flow(flow)) | (End::Flow(flow), End::Element(data)) => self.halves(data, flow, direction),
            (End::Element(from), End::Element(to)) => match said(self.side(from), self.side(to), direction) {
                Said::InputOfTarget => Some(Becomes::Input),
                Said::OutputOfSource => Some(Becomes::Output),
                Said::Association => None,
            },
            _ => None,
        };
        let home = self.homes.of_association(self.home(from), self.home(to));
        Some(Flow { shape: wire.shape, becomes: becomes.unwrap_or(Becomes::Association(direction)), from, to, home })
    }

    /// The two data associations that an association between the element `data` and the flow at `flow` stands for, when it is data on a sequence flow that both ends can take.
    fn halves(&self, data: usize, flow: usize, direction: Direction) -> Option<Becomes> {
        let flow = self.flow(flow).filter(|_| self.side(data) == Side::Data)?;
        match (flow.becomes, flow.from, flow.to) {
            (Becomes::Sequence(_), End::Element(source), End::Element(target)) if goes_along(self.side(source), self.side(target), direction) => {
                Some(Becomes::Halves { source, target })
            }
            _ => None,
        }
    }

    fn side(&self, at: usize) -> Side {
        let element = self.read.graph.elements.get(at);
        element.map_or(Side::Other, |element| Side::of(element, attached_to(element).is_some_and(|activity| self.in_file(activity).is_some())))
    }

    /// The place of the connector that the shape `shape` is or is in. A plain line is nothing of the process by itself, so that nothing else is said to be in it.
    fn wire_at(&self, shape: u32) -> Option<usize> {
        match self.things.at(self.read, shape) {
            Some(Thing::Flow(flow)) => self.places.get(&flow).copied(),
            Some(_) => None,
            None => self.places.get(&shape).copied(),
        }
    }

    fn flow(&self, at: usize) -> Option<&Flow> {
        self.made.get(at)?.as_ref()
    }

    /// Whether the connector `at` is one element of the file, which another may name.
    fn is_named(&self, at: usize) -> bool {
        self.flow(at).is_some_and(|flow| !matches!(flow.becomes, Becomes::Halves { .. }))
    }

    fn kind(&self, at: usize) -> Option<ElementKind> {
        self.read.graph.elements.get(at).map(|element| element.kind)
    }

    /// The element `at`, when the file has it. A frame that holds nothing of the page is none.
    fn in_file(&self, at: usize) -> Option<usize> {
        self.read.stands.element(at).filter(|_| self.kind(at) != Some(ElementKind::Pool)).map(|_| at)
    }
}

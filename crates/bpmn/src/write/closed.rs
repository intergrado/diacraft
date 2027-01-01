//! The check, before the first byte, that every reference of a file names an element of the file, of a kind that may stand there.
//!
//! It goes over the model, the diagram and the ids alone. Names of another namespace than BPMN's and DiaCraft's own, which are kept beside the file, are no reference of it.

use std::collections::{HashMap, HashSet};

use super::contents::{Contents, Met, is_port};
use super::event::boundary_of;
use super::ids::is_id;
use super::model::{Artifact, Called, DataFlow, File, Key, Lane, Node, NodeKind, Page, Plane, Work};
use super::part::{Part, Place};
use super::{Ids, Refusal};

/// Most characters of the id of an element.
const MOST_CHARS: usize = 255;
/// Most characters of an id that is made from another, as that of a shape of the diagram is from its element's.
const MOST_MADE_CHARS: usize = 1_024;

const FLOW_NODES: &[Kind] = &[Kind::Activity, Kind::SubProcess, Kind::Event, Kind::Gateway];
const ACTIVITIES: &[Kind] = &[Kind::Activity, Kind::SubProcess];
const MESSAGE_ENDS: &[Kind] = &[Kind::Participant, Kind::Activity, Kind::SubProcess, Kind::Event];
/// What has a shape of its own.
const SHAPED: &[Kind] = &[
    Kind::Participant,
    Kind::Lane,
    Kind::Activity,
    Kind::SubProcess,
    Kind::Event,
    Kind::Gateway,
    Kind::Data,
    Kind::Annotation,
    Kind::Group,
    Kind::Message,
];
/// What has an edge of its own.
const LINES: &[Kind] = &[Kind::SequenceFlow, Kind::MessageFlow, Kind::Association, Kind::DataAssociation];
/// Everything that is drawn, the line that stands for two halves last.
const DRAWN: &[Kind] = &[
    Kind::Participant,
    Kind::Lane,
    Kind::Activity,
    Kind::SubProcess,
    Kind::Event,
    Kind::Gateway,
    Kind::Data,
    Kind::Annotation,
    Kind::Group,
    Kind::Message,
    Kind::SequenceFlow,
    Kind::MessageFlow,
    Kind::Association,
    Kind::DataAssociation,
    Kind::DataHalf,
];

/// What an association may end at: everything of [`DRAWN`] but its last, for no element has the id of the line that stands for two halves.
const LINKED: &[Kind] = match DRAWN.split_last() {
    Some((_, linked)) => linked,
    None => &[],
};

/// The table of the fields that name an element, each with the kinds that may stand there.
const SEQUENCE_SOURCE: Rule = Rule { name: "sourceRef", kinds: FLOW_NODES };
const SEQUENCE_TARGET: Rule = Rule { name: "targetRef", kinds: FLOW_NODES };
const MESSAGE_SOURCE: Rule = Rule { name: "sourceRef", kinds: MESSAGE_ENDS };
const MESSAGE_TARGET: Rule = Rule { name: "targetRef", kinds: MESSAGE_ENDS };
const ASSOCIATION_SOURCE: Rule = Rule { name: "sourceRef", kinds: LINKED };
const ASSOCIATION_TARGET: Rule = Rule { name: "targetRef", kinds: LINKED };
const INPUT_DATA: Rule = Rule { name: "sourceRef", kinds: &[Kind::Data] };
const OUTPUT_DATA: Rule = Rule { name: "targetRef", kinds: &[Kind::Data] };
const ATTACHED_TO: Rule = Rule { name: "attachedToRef", kinds: ACTIVITIES };
const DEFAULT: Rule = Rule { name: "default", kinds: &[Kind::SequenceFlow] };
const MEMBER: Rule = Rule { name: "flowNodeRef", kinds: FLOW_NODES };
const CALLS: Rule = Rule { name: "calledElement", kinds: &[Kind::Process] };
const RESOURCE: Rule = Rule { name: "resourceRef", kinds: &[Kind::Resource] };
const MESSAGE: Rule = Rule { name: "messageRef", kinds: &[Kind::Message] };
const PROCESS: Rule = Rule { name: "processRef", kinds: &[Kind::Process] };
const PLANE_COLLABORATION: Rule = Rule { name: "bpmnElement", kinds: &[Kind::Collaboration] };
const PLANE_PROCESS: Rule = Rule { name: "bpmnElement", kinds: &[Kind::Process] };
const PLANE_ACTIVITY: Rule = Rule { name: "bpmnElement", kinds: &[Kind::SubProcess] };
const SHAPE: Rule = Rule { name: "bpmnElement", kinds: SHAPED };
const EDGE: Rule = Rule { name: "bpmnElement", kinds: LINES };
/// An edge that stands for the two associations of data joined to a flow names no element, but is made from their key.
const HALVES_EDGE: Rule = Rule { name: "bpmnElement", kinds: &[Kind::DataHalf] };
const FROM: Rule = Rule { name: "sourceElement", kinds: DRAWN };
const TO: Rule = Rule { name: "targetElement", kinds: DRAWN };

/// The elements of a file, by their keys.
#[derive(Default)]
struct Elements {
    kinds: HashMap<Key, Kind>,
    /// The halves of the data joined to a flow that were met: the key of the line, and whether it brings data in.
    halves: HashSet<(Key, bool)>,
    /// What the diagrams draw.
    drawn: HashSet<Key>,
}

/// A field that names an element: what it is called in the file, and what may stand there.
#[derive(Clone, Copy)]
struct Rule {
    name: &'static str,
    kinds: &'static [Kind],
}

/// What an element of a file is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Definitions,
    Diagram,
    Collaboration,
    Participant,
    MessageFlow,
    Process,
    Lane,
    Activity,
    SubProcess,
    Event,
    Gateway,
    Data,
    Annotation,
    Group,
    Association,
    SequenceFlow,
    DataAssociation,
    DataHalf,
    Message,
    Resource,
}

impl Elements {
    /// Every element of `file`, whose `contents` are what it holds. Refused when two stand at one key, for they would have one id.
    fn of(file: &File, contents: &Contents<'_>, ids: &Ids) -> Result<Elements, Refusal> {
        let mut all = Elements::default();
        all.add(Key::Definitions, Kind::Definitions, ids)?;
        for message in &file.messages {
            all.add(message.key, Kind::Message, ids)?;
        }
        for resource in &file.resources {
            all.add(resource.key, Kind::Resource, ids)?;
        }
        for page in &file.pages {
            all.add(Key::Diagram(page.page), Kind::Diagram, ids)?;
        }
        for met in &contents.met {
            all.add_met(*met, ids)?;
        }
        Ok(all)
    }

    fn add(&mut self, key: Key, kind: Kind, ids: &Ids) -> Result<(), Refusal> {
        match self.kinds.insert(key, kind) {
            Some(_) => Err(twice(key, ids)),
            None => Ok(()),
        }
    }

    fn add_met(&mut self, met: Met<'_>, ids: &Ids) -> Result<(), Refusal> {
        let Some(key) = met.key() else { return Ok(()) };
        let kind = match met {
            Met::Collaboration(_) => Kind::Collaboration,
            Met::Participant(_) => Kind::Participant,
            Met::Message(_) => Kind::MessageFlow,
            Met::Artifact(Artifact::Annotation { .. }) => Kind::Annotation,
            Met::Artifact(Artifact::Group { .. }) => Kind::Group,
            Met::Artifact(Artifact::Association { .. }) => Kind::Association,
            Met::Process(_) => Kind::Process,
            Met::Lane(_) | Met::Lanes { .. } => Kind::Lane,
            Met::Node(node) => return self.add_node(node, ids),
            Met::Data { .. } => Kind::Data,
            Met::Flow(_) => Kind::SequenceFlow,
        };
        self.add(key, kind, ids)
    }

    fn add_node(&mut self, node: &Node, ids: &Ids) -> Result<(), Refusal> {
        let kind = match &node.kind {
            NodeKind::Activity { work: Work::SubProcess { .. }, .. } => Kind::SubProcess,
            NodeKind::Activity { .. } => Kind::Activity,
            NodeKind::Event { .. } => Kind::Event,
            NodeKind::Gateway(_) => Kind::Gateway,
        };
        self.add(node.common.key, kind, ids)?;
        // The contents leave an input or an output of a process in a sub-process out, and the writing of the activity says what is wrong with it.
        if let NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } = &node.kind {
            for data in content.data.iter().filter(|data| is_port(data)) {
                self.add(data.common.key, Kind::Data, ids)?;
            }
        }
        for flow in &node.inputs {
            self.add_data_flow(flow, true, ids)?;
        }
        for flow in &node.outputs {
            self.add_data_flow(flow, false, ids)?;
        }
        Ok(())
    }

    /// The two halves of data joined to a flow have the key of the drawn line, one on each side.
    fn add_data_flow(&mut self, flow: &DataFlow, is_input: bool, ids: &Ids) -> Result<(), Refusal> {
        let key = flow.common.key;
        if !flow.is_half {
            return self.add(key, Kind::DataAssociation, ids);
        }
        if !self.halves.insert((key, is_input)) {
            return Err(twice(key, ids));
        }
        match self.kinds.insert(key, Kind::DataHalf) {
            None | Some(Kind::DataHalf) => Ok(()),
            Some(_) => Err(twice(key, ids)),
        }
    }

    fn require(&self, rule: Rule, key: Key) -> Result<(), Refusal> {
        match self.kinds.get(&key) {
            Some(kind) if rule.kinds.contains(kind) => Ok(()),
            _ => Err(names_nothing(rule)),
        }
    }

    /// The references of an element of the model. `members` are the flow nodes that stand in a lane so far.
    fn references(&self, met: Met<'_>, members: &mut HashSet<Key>) -> Result<(), Refusal> {
        match met {
            Met::Participant(participant) => participant.process.map_or(Ok(()), |process| self.require(PROCESS, process)),
            Met::Message(flow) => {
                self.require(MESSAGE_SOURCE, flow.source)?;
                self.require(MESSAGE_TARGET, flow.target)?;
                flow.message.map_or(Ok(()), |message| self.require(MESSAGE, message))
            }
            Met::Artifact(Artifact::Association { source, target, .. }) => {
                self.require(ASSOCIATION_SOURCE, *source)?;
                self.require(ASSOCIATION_TARGET, *target)
            }
            Met::Lane(lane) => self.lane_members(lane, members),
            Met::Node(node) => self.node_references(node),
            Met::Flow(flow) => {
                self.require(SEQUENCE_SOURCE, flow.source)?;
                self.require(SEQUENCE_TARGET, flow.target)
            }
            Met::Collaboration(_) | Met::Artifact(_) | Met::Process(_) | Met::Lanes { .. } | Met::Data { .. } => Ok(()),
        }
    }

    fn lane_members(&self, lane: &Lane, members: &mut HashSet<Key>) -> Result<(), Refusal> {
        for member in &lane.members {
            self.require(MEMBER, *member)?;
            if !members.insert(*member) {
                return Err(Refusal::Fault("a flow node stands in two lanes".to_owned()));
            }
        }
        Ok(())
    }

    fn node_references(&self, node: &Node) -> Result<(), Refusal> {
        if let Some(default) = node.default {
            self.require(DEFAULT, default)?;
        }
        match &node.kind {
            NodeKind::Activity { work: Work::Call(Called::Process(process)), .. } => self.require(CALLS, *process)?,
            NodeKind::Event { position, attached_to, .. } => {
                if let Some(activity) = boundary_of(*position, *attached_to) {
                    self.require(ATTACHED_TO, activity)?;
                }
            }
            NodeKind::Activity { .. } | NodeKind::Gateway(_) => {}
        }
        self.roles(node)?;
        for flow in &node.inputs {
            self.require(INPUT_DATA, flow.data)?;
        }
        for flow in &node.outputs {
            self.require(OUTPUT_DATA, flow.data)?;
        }
        Ok(())
    }

    /// The resources that `node` names, each once in a role, for the id of the element that says a role is made of the two.
    fn roles(&self, node: &Node) -> Result<(), Refusal> {
        let mut held = HashSet::new();
        for role in &node.roles {
            self.require(RESOURCE, role.resource)?;
            if !held.insert(*role) {
                return Err(Refusal::Fault("an activity names a resource twice in one role".to_owned()));
            }
        }
        Ok(())
    }

    /// The references of the diagram of `page`, each element drawn once in the whole file.
    fn diagram(&mut self, page: &Page, ids: &Ids) -> Result<(), Refusal> {
        match page.plane {
            Plane::Collaboration => self.require(PLANE_COLLABORATION, Key::Collaboration(page.page))?,
            Plane::Process => self.require(PLANE_PROCESS, Key::PageProcess(page.page))?,
            Plane::Activity(activity) => self.require(PLANE_ACTIVITY, activity)?,
        }
        for shape in &page.diagram.shapes {
            self.require(SHAPE, shape.of)?;
            self.draw(shape.of, ids)?;
        }
        for edge in &page.diagram.edges {
            self.require(if edge.names_element { EDGE } else { HALVES_EDGE }, edge.key)?;
            self.draw(edge.key, ids)?;
            if edge.points.len() < 2 {
                return Err(Refusal::Fault("an edge has fewer than two points".to_owned()));
            }
        }
        Ok(())
    }

    fn draw(&mut self, of: Key, ids: &Ids) -> Result<(), Refusal> {
        if self.drawn.insert(of) { Ok(()) } else { Err(twice(of, ids)) }
    }

    /// The ends that an edge of `page` names beside the model's own, each a shape or an edge of the file.
    fn ends(&self, page: &Page) -> Result<(), Refusal> {
        for edge in &page.diagram.edges {
            for (rule, end) in [(FROM, edge.from), (TO, edge.to)] {
                if let Some(end) = end {
                    self.require(rule, end)?;
                    if !self.drawn.contains(&end) {
                        return Err(names_nothing(rule));
                    }
                }
            }
        }
        Ok(())
    }
}

/// Refuses a file in which something names an element that is not in it, or is of a kind that may not stand there, or in which two have one id. The first that is found ends the check.
pub(super) fn check(file: &File, contents: &Contents<'_>, ids: &Ids) -> Result<(), Refusal> {
    sound_ids(ids.all())?;
    let mut elements = Elements::of(file, contents, ids)?;
    let mut members = HashSet::new();
    for met in &contents.met {
        elements.references(*met, &mut members)?;
    }
    for page in &file.pages {
        elements.diagram(page, ids)?;
    }
    file.pages.iter().try_for_each(|page| elements.ends(page))
}

/// Refuses ids that are no XML names without a colon, or too long, or that stand twice.
fn sound_ids<'i>(given: impl Iterator<Item = (Place, &'i str)>) -> Result<(), Refusal> {
    let mut seen = HashSet::new();
    for ((key, part), id) in given {
        // The line of an annotation's leader is named after the annotation, and a resource may have a number after the id that it had.
        let is_made = part != Part::Itself || matches!(key, Key::Leader { .. } | Key::Resource(_) | Key::OtherResource(_));
        let most = if is_made { MOST_MADE_CHARS } else { MOST_CHARS };
        if !is_id(id, most) {
            let shown: String = id.chars().take(80).collect();
            return Err(Refusal::Fault(format!("the id {shown} is no XML name without a colon of at most {most} characters")));
        }
        if !seen.insert(id) {
            let shown: String = id.chars().take(80).collect();
            return Err(Refusal::Fault(format!("the id {shown} stands twice")));
        }
    }
    Ok(())
}

fn names_nothing(rule: Rule) -> Refusal {
    Refusal::Fault(format!("{} names nothing", rule.name))
}

/// The fault of two elements at one key, which would have one id.
fn twice(key: Key, ids: &Ids) -> Refusal {
    Refusal::Fault(format!("the id {} stands twice", ids.id(key).unwrap_or("of an element")))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/write/closed/tests.rs"]
mod tests;

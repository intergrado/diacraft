//! The giving of the ids: first the kept ones, and then the made ones in the order of the file.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::sync::Arc;

use super::Ids;
use crate::write::contents::{Contents, Met, is_port};
use crate::write::details::{Claim, Claims};
use crate::write::event::definitions;
use crate::write::model::{Artifact, Called, DataFlow, DataKind, File, Key, Node, NodeKind, Page, Process, Role, RoleKind, Text, Work};
use crate::write::part::{Part, Place, association};

/// Most characters of an id that the drawing keeps.
pub(crate) const MOST_CHARS: usize = 255;

/// What stands after the id of a data association in that of the input or the output which the writer makes for it.
const PORT: &str = "_port";

impl Ids {
    /// Gives the ids that the drawing keeps, in its rows and as `claims`. Of two that are alike the one with the lowest page ID and then the lowest shape ID stays. A later one in the details
    /// gets a number after it, which makes it none of those that are kept and none of `taken`.
    pub(super) fn keep<'t>(&mut self, file: &File, contents: &Contents<'_>, claims: &Claims<'_>, taken: impl IntoIterator<Item = &'t str>) {
        let mut held: HashSet<Key> = contents.met.iter().filter_map(|met| met.key()).collect();
        held.insert(Key::Definitions);
        held.extend(file.messages.iter().map(|message| message.key));
        held.extend(file.resources.iter().map(|resource| resource.key));
        held.extend(file.pages.iter().map(|page| Key::Diagram(page.page)));
        for met in &contents.met {
            if let Met::Node(node) = met {
                held.extend(node.inputs.iter().chain(&node.outputs).map(|flow| flow.common.key));
            }
        }
        let mut kept: Vec<&(Key, Text)> = file.kept.iter().filter(|(key, _)| held.contains(key)).collect();
        kept.sort_by(|(one, one_id), (other, other_id)| first_holder(*one, *other).then_with(|| one_id.cmp(other_id)));
        kept.dedup_by_key(|(key, _)| *key);
        let mut kept = kept.into_iter().peekable();
        let mut free: Vec<Option<Text>> = Vec::with_capacity(claims.all.len());
        for claim in &claims.all {
            while let Some((key, id)) = kept.next_if(|(key, _)| first_holder(*key, claim.key) != Ordering::Greater) {
                self.keep_row(*key, id);
            }
            let id = Text::from(claim.id);
            free.push(self.take(&id).then_some(id));
        }
        kept.for_each(|(key, id)| self.keep_row(*key, id));
        self.keep_shared(contents);
        self.taken.extend(claims.words.iter().copied().map(Text::from));
        self.taken.extend(taken.into_iter().map(Text::from));
        for (claim, free) in claims.all.iter().zip(free) {
            let id = free.unwrap_or_else(|| self.numbered(claim.id));
            self.give_claimed(claim, id);
        }
    }

    fn keep_row(&mut self, key: Key, id: &Text) {
        if is_id(id, MOST_CHARS) && self.take(id) {
            self.given.insert((key, Part::Itself), Arc::clone(id));
        } else {
            self.replaced.push(key);
        }
    }

    /// Gives the data object or the data store behind a reference the id that all its references keep, when that can stand in the file and is free. One that gets none here has one
    /// made from its first reference's.
    fn keep_shared(&mut self, contents: &Contents<'_>) {
        let objects = contents.met.iter().filter_map(|met| match met {
            Met::Data { data, .. } if contents.first(data.common.key) == data.common.key => match &data.kind {
                DataKind::Object { shared: Some(word), .. } => Some((data.common.key, Part::Object, word)),
                _ => None,
            },
            _ => None,
        });
        let stores = contents.stores.iter().filter_map(|store| match &store.kind {
            DataKind::Store { shared: Some(word) } => Some((store.common.key, Part::Store, word)),
            _ => None,
        });
        let mut wanted: Vec<_> = objects.chain(stores).collect();
        wanted.sort_by(|(one, ..), (other, ..)| first_holder(*one, *other));
        for (key, part, word) in wanted {
            if is_id(word, MOST_CHARS) && self.take(word) {
                self.given.insert((key, part), Arc::clone(word));
            }
        }
    }

    /// Gives what claims an id the id `id`.
    fn give_claimed(&mut self, claim: &Claim<'_>, id: Text) {
        match claim.child {
            Some(child) => self.inner.entry((claim.at, child)).or_default().push(id),
            None => {
                self.given.entry(claim.at).or_insert(id);
            }
        }
    }

    /// Gives `place` the id of the kept element that stands in its place: the child with the number `child` of the details of the element at `at`. Whichever of the two is written has it. Of
    /// several the first with an id gives it.
    pub(super) fn share(&mut self, place: Place, at: Place, child: usize) {
        if let Some(id) = self.inner(at, child).first().map(Arc::clone) {
            self.given.entry(place).or_insert(id);
        }
    }

    /// `wanted`, which is taken, with the first number after it that makes it free.
    fn numbered(&mut self, wanted: &str) -> Text {
        let mut number = self.numbers.get(wanted).copied().unwrap_or(0);
        loop {
            // One of these is free, for they are more than the ids that are taken.
            number = number.saturating_add(1);
            let id = Text::from(format!("{wanted}_{number}"));
            if self.take(&id) || number == usize::MAX {
                self.numbers.insert(wanted.to_owned(), number);
                return id;
            }
        }
    }

    /// Gives the root and what stands at it before the collaborations and the processes their ids.
    pub(super) fn give_roots(&mut self, file: &File, contents: &Contents<'_>) {
        self.give_own(Key::Definitions, "definitions");
        for message in &file.messages {
            self.give_own(message.key, "message");
        }
        if !contents.values.is_empty() {
            self.give((Key::Definitions, Part::Category), "category".to_owned());
        }
        let mut count = 0_usize;
        for (at, value) in contents.values.iter().enumerate() {
            let place = (Key::Definitions, Part::Value(at));
            if let Some(group) = value.group {
                self.give_own(group, "artifact");
                self.give_after((group, Part::Itself), place, "_value");
            } else {
                count = count.saturating_add(1);
                self.give(place, format!("category_value_{count}"));
            }
        }
        for store in &contents.stores {
            self.give_own(store.common.key, "data");
            self.give_part(store.common.key, Part::Store, "_store");
        }
        for resource in &file.resources {
            self.give_own(resource.key, "resource");
        }
        for met in &contents.met {
            if let Met::Node(Node { common, kind: NodeKind::Activity { work: Work::Call(Called::GlobalTask(_)), .. }, .. }) = met {
                self.give_own(common.key, "activity");
                if contents.first_call(common.key) == common.key {
                    self.give_part(common.key, Part::Called, "_called");
                }
            }
        }
    }

    /// Gives a thing of a collaboration or a process its id, and those of what the writer makes for it.
    pub(super) fn give_met(&mut self, met: Met<'_>, contents: &Contents<'_>) {
        match met {
            Met::Collaboration(collaboration) => self.give_own(collaboration.common.key, "collaboration"),
            Met::Participant(participant) => self.give_own(participant.common.key, "pool"),
            Met::Message(flow) => self.give_own(flow.common.key, "flow"),
            Met::Artifact(Artifact::Annotation { common, .. } | Artifact::Group { common, .. }) => self.give_own(common.key, "artifact"),
            Met::Artifact(Artifact::Association { common, .. }) => self.give_own(common.key, "flow"),
            Met::Process(process) => self.give_process(process),
            Met::Lanes { of, at, .. } => self.give_part(of, Part::Lanes(at), "_lanes"),
            Met::Lane(lane) => self.give_own(lane.common.key, "lane"),
            Met::Node(node) => self.give_node(node),
            Met::Data { data, .. } => {
                let key = data.common.key;
                self.give_own(key, "data");
                let state = match &data.kind {
                    DataKind::Object { state, .. } => {
                        if contents.first(key) == key {
                            self.give_part(key, Part::Object, "_object");
                        }
                        state
                    }
                    DataKind::Input { state, .. } | DataKind::Output { state, .. } => state,
                    DataKind::Store { .. } => return,
                };
                if !state.is_empty() {
                    self.give_part(key, Part::State, "_state");
                }
            }
            Met::Flow(flow) => self.give_own(flow.common.key, "flow"),
        }
    }

    /// Gives a diagram its id, and those of its plane, its shapes and its edges.
    pub(super) fn give_diagram(&mut self, page: &Page) {
        let key = Key::Diagram(page.page);
        self.give_own(key, "diagram");
        self.give_part(key, Part::Plane, "_plane");
        let drawn = page.diagram.shapes.iter().map(|shape| shape.of).chain(page.diagram.edges.iter().map(|edge| edge.key));
        for of in drawn {
            self.give_part(of, Part::Drawn, "_di");
        }
    }

    fn give_process(&mut self, process: &Process) {
        let key = process.common.key;
        self.give_own(key, "process");
        if process.content.data.iter().any(is_port) {
            self.give_part(key, Part::Io, "_io");
            self.give_part(key, Part::Inputs, "_inputs");
            self.give_part(key, Part::Outputs, "_outputs");
        }
    }

    fn give_node(&mut self, node: &Node) {
        let key = node.common.key;
        match &node.kind {
            NodeKind::Activity { .. } => {
                self.give_own(key, "activity");
                if !node.inputs.is_empty() || !node.outputs.is_empty() {
                    self.give_part(key, Part::Io, "_io");
                    self.give_part(key, Part::Inputs, "_inputs");
                    self.give_part(key, Part::Outputs, "_outputs");
                }
                self.give_data_flows(node);
                for role in &node.roles {
                    self.give_role(key, role);
                }
            }
            NodeKind::Event { triggers, .. } => {
                self.give_own(key, "event");
                self.give_data_flows(node);
                if !node.inputs.is_empty() {
                    self.give_part(key, Part::Inputs, "_inputs");
                }
                if !node.outputs.is_empty() {
                    self.give_part(key, Part::Outputs, "_outputs");
                }
                for at in 0..definitions(triggers).count() {
                    let ending = if at == 0 { "_definition".to_owned() } else { format!("_definition_{}", at.saturating_add(1)) };
                    self.give_part(key, Part::Definition(at), &ending);
                }
            }
            NodeKind::Gateway(_) => self.give_own(key, "gateway"),
        }
    }

    /// Gives the data associations of a flow node their ids, and those of what they end on.
    fn give_data_flows(&mut self, node: &Node) {
        let mut give = |flow: &DataFlow, is_input: bool| {
            let key = flow.common.key;
            self.give_own(key, "flow");
            let (own, port) = association(flow, is_input);
            if flow.is_half {
                self.give_after((key, Part::Itself), own, if is_input { "_input" } else { "_output" });
            }
            self.give_after(own, port, PORT);
        };
        node.inputs.iter().for_each(|flow| give(flow, true));
        node.outputs.iter().for_each(|flow| give(flow, false));
    }

    fn give_role(&mut self, activity: Key, role: &Role) {
        let word = match role.kind {
            RoleKind::Responsible => "responsible",
            RoleKind::Accountable => "accountable",
            RoleKind::Consulted => "consulted",
            RoleKind::Informed => "informed",
            RoleKind::Simulation => "simulation",
        };
        let Some(resource) = self.id(role.resource) else { return };
        let ending = format!("_{word}_{}", resource.strip_prefix("resource_").unwrap_or(resource));
        self.give_part(activity, Part::Role(*role), &ending);
    }

    /// Gives the element of `key` its id, when it has none. `noun` is what the id begins with.
    fn give_own(&mut self, key: Key, noun: &str) {
        let wanted = match key {
            Key::Definitions => "definitions".to_owned(),
            Key::Collaboration(page) => format!("collaboration_{page}"),
            Key::Diagram(page) => format!("diagram_{page}"),
            Key::PageProcess(page) => format!("process_{page}"),
            Key::PoolProcess { page, shape } => format!("process_{page}_{shape}"),
            Key::Shape { page, shape } => format!("{noun}_{page}_{shape}"),
            Key::Resource(number) => format!("resource_{number}"),
            Key::OtherResource(number) => format!("resource_other_{number}"),
            Key::Leader { page, shape } => {
                let annotation = Key::Shape { page, shape };
                self.give_own(annotation, "artifact");
                return self.give_after((annotation, Part::Itself), (key, Part::Itself), "_line");
            }
        };
        self.give((key, Part::Itself), wanted);
    }

    /// Gives the part `part` of `key` its id: that of the key's own element, and `ending`.
    fn give_part(&mut self, key: Key, part: Part, ending: &str) {
        self.give_after((key, Part::Itself), (key, part), ending);
    }

    /// Gives `place` the id of `from` and `ending`, when `from` has one.
    fn give_after(&mut self, from: Place, place: Place, ending: &str) {
        if let Some(id) = self.part(from) {
            let wanted = format!("{id}{ending}");
            self.give(place, wanted);
        }
    }

    /// Gives `place` the id `wanted`, when it has none. One that is taken gets the first number after it that makes it free.
    fn give(&mut self, place: Place, wanted: String) {
        if self.given.contains_key(&place) {
            return;
        }
        let mut id: Text = Text::from(wanted.as_str());
        // One of these is free, for they are more than the ids that are taken.
        for number in 1..=self.taken.len().saturating_add(1) {
            if self.take(&id) {
                break;
            }
            id = Text::from(format!("{wanted}_{number}"));
        }
        self.given.insert(place, id);
    }

    /// Takes `id`. → whether it was free.
    fn take(&mut self, id: &Text) -> bool {
        self.steps = self.steps.saturating_add(1);
        self.taken.insert(Arc::clone(id))
    }
}

/// Whether `id` can stand in a file: an XML name without a colon, of at most `most` characters.
pub(crate) fn is_id(id: &str, most: usize) -> bool {
    id.chars().nth(most).is_none() && !id.contains(':') && diacraft_container::xml::is_name(id)
}

/// The ids of the data associations that an input or an output called `id` may be made for: the writer calls it by the id of its association, with a number behind that when the name was taken.
pub(crate) fn made_for(id: &str) -> impl Iterator<Item = &str> {
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let numbered = id.rsplit_once('_').filter(|(_, number)| is_number(number)).map(|(id, _)| id);
    [Some(id), numbered].into_iter().flatten().filter_map(|id| id.strip_suffix(PORT))
}

/// Which of two that keep one thing, such as an id, has it: the first in this order. It is the one with the lowest page ID and then the lowest shape ID, what belongs to the page before its
/// shapes. DiaCraft gives new IDs upward, so that the original keeps it and not its copy, whatever stands in front.
pub fn first_holder(one: Key, other: Key) -> Ordering {
    rank(one).cmp(&rank(other))
}

fn rank(key: Key) -> (u32, u32, u8) {
    match key {
        Key::Definitions => (0, 0, 0),
        Key::Resource(number) => (0, number, 1),
        Key::OtherResource(number) => (0, number, 2),
        Key::PageProcess(page) => (page, 0, 3),
        Key::Collaboration(page) => (page, 0, 4),
        Key::Diagram(page) => (page, 0, 5),
        Key::PoolProcess { page, shape } => (page, shape, 6),
        Key::Shape { page, shape } => (page, shape, 7),
        Key::Leader { page, shape } => (page, shape, 8),
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/bpmn/src/write/ids/give/kani_proofs.rs"]
mod kani_proofs;

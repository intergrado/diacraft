//! Follows the references of a file once it is read, each one step, and counts those that name nothing here.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use crate::limits::{MAX_JOINED_BYTES, MAX_ROLES_EACH};
use crate::model::{Condition, Form, Kind, Label, Leaves, Of, Position, Role, RoleKind, Task, Trigger};
use crate::notes::{case, class};
use crate::raw::{Origin, Owner, Raw, RawNode, RawRole, Ref, Sort};
use crate::text::Gathered;

/// Something a connector can be at, as a place in the file's lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Thing {
    Node(usize),
    Flow(usize),
    Participant(usize),
    Lane(usize),
    /// Nothing: the point where the connector's own path ends.
    Point,
}

/// The two sides of a flow: what it may start from, the first that is drawn, and where it goes.
#[derive(Debug, Default)]
pub(crate) struct Sides {
    pub(crate) from: Vec<Thing>,
    pub(crate) to: Vec<Thing>,
}

/// A file with its references followed.
pub(crate) struct Model<'a> {
    pub(crate) raw: Raw<'a>,
    /// For each flow, its sides. `None` for one that a reference of keeps from being made, which is counted.
    pub(crate) sides: Vec<Option<Sides>>,
    pub(crate) conditions: Vec<Condition>,
    /// For each node, the activity it is attached to.
    pub(crate) attached: Vec<Option<usize>>,
    /// For each participant, the process it shows. A process is shown by the first that names it.
    pub(crate) shows: Vec<Option<usize>>,
    /// The data objects and the data stores some reference stands for.
    pub(crate) referred: HashSet<usize>,
    /// The references that have the state of the data object they stand for.
    pub(crate) lent: HashSet<usize>,
    /// The data associations of the file, in its order.
    pub(crate) carried: HashMap<Carried, VecDeque<usize>>,
    /// The last association of each kind that an edge of data on a flow stood for.
    pub(crate) stood: HashMap<Carried, usize>,
    /// How many bytes of joined category lists may still be made.
    joined_left: usize,
}

/// Which data associations go one way between one step and one data element: the step, the data and whether the data comes out of the step.
pub(crate) type Carried = (usize, usize, bool);

impl<'a> Model<'a> {
    pub(crate) fn resolve(raw: Raw<'a>) -> Model<'a> {
        let mut model = Model {
            raw,
            sides: Vec::new(),
            conditions: Vec::new(),
            attached: Vec::new(),
            shows: Vec::new(),
            referred: HashSet::new(),
            lent: HashSet::new(),
            carried: HashMap::new(),
            stood: HashMap::new(),
            joined_left: MAX_JOINED_BYTES,
        };
        for at in 0..model.raw.nodes.len() {
            let attached = model.node(at);
            model.attached.push(attached);
        }
        for at in 0..model.raw.flows.len() {
            let sides = model.sides(at);
            model.sides.push(sides);
        }
        model.conditions();
        model.participants();
        model.sort_carried();
        model.tags();
        model
    }

    /// Follows what the node at `at` names. → the activity it is attached to.
    fn node(&mut self, at: usize) -> Option<usize> {
        let node = self.raw.nodes.get(at)?;
        let (id, origin) = (node.id, node.origin);
        // The way an element takes when no condition holds has to be there.
        if let Some(default) = node.default
            && !matches!(self.raw.owner(&default), Some(Owner::Flow(_)))
        {
            self.raw.unresolved(id, &default);
        }
        let refers = self.raw.nodes.get(at)?.refers;
        match origin {
            Origin::Step => self.called(at, refers),
            Origin::DataObjectReference | Origin::DataStoreReference => self.stands_for(at, refers),
            Origin::Group => self.grouped(at, refers),
            Origin::Boundary => {
                let to = refers.as_ref().and_then(|refers| self.raw.owner(refers));
                if let Some(Owner::Node(to)) = to
                    && self.raw.nodes.get(to).is_some_and(|node| matches!(node.kind, Kind::Activity { .. }))
                {
                    self.trigger(at);
                    return Some(to);
                }
                if let Some(refers) = refers {
                    self.raw.unresolved(id, &refers);
                }
            }
            Origin::DataObject | Origin::ProcessData | Origin::DataStore | Origin::Message | Origin::Annotation => {}
        }
        self.trigger(at);
        self.data(at);
        None
    }

    /// Finds what a call activity calls. A call of what is not in the file is a call of a process kept elsewhere.
    fn called(&mut self, at: usize, calls: Option<Ref<'a>>) {
        let Some(calls) = calls else { return };
        let owner = self.raw.owner(&calls);
        if !matches!(owner, Some(Owner::GlobalTask(_) | Owner::Process(_))) {
            self.raw.calls_elsewhere = self.raw.calls_elsewhere.saturating_add(1);
        }
        let called = if let Some(Owner::GlobalTask(task)) = owner { Form::CallOfTask(task) } else { Form::CallOfProcess };
        if let Some(Kind::Activity { form: form @ Form::CallOfTask(Task::Plain), .. }) = self.raw.nodes.get_mut(at).map(|node| &mut node.kind) {
            *form = called;
        }
    }

    /// Gives a reference to a data object or a data store what it lacks of the thing it stands for.
    fn stands_for(&mut self, at: usize, refers: Option<Ref<'a>>) {
        let Some(refers) = refers else { return };
        let wanted = match self.raw.origin(at) {
            Some(Origin::DataObjectReference) => Origin::DataObject,
            _ => Origin::DataStore,
        };
        let found = match self.raw.owner(&refers) {
            Some(Owner::Node(to)) if self.raw.origin(to) == Some(wanted) => to,
            _ => {
                let id = self.raw.nodes.get(at).map_or("", |node| node.id);
                return self.raw.unresolved(id, &refers);
            }
        };
        self.referred.insert(found);
        let Raw { nodes, kept, .. } = &mut self.raw;
        let of = |node: &RawNode<'_>| (Arc::clone(&node.name), node.kind.clone(), kept.find(&node.settings, Of::State));
        let Some((name, kind, settings)) = nodes.get(found).map(of) else { return };
        let Some(node) = nodes.get_mut(at) else { return };
        if node.name.is_empty() {
            node.text = Arc::clone(&name);
            node.name = name;
        }
        if let (Kind::Data { is_collection, state, .. }, Kind::Data { is_collection: many, state: theirs, .. }) = (&mut node.kind, kind) {
            *is_collection = many;
            if state.is_empty() {
                if !theirs.is_empty() {
                    self.lent.insert(at);
                }
                *state = theirs;
                // The state comes with what other programs say of it.
                if kept.find(&node.settings, Of::State).is_none() {
                    node.settings.extend(settings);
                }
            }
        }
    }

    fn grouped(&mut self, at: usize, category: Option<Ref<'a>>) {
        let label = match category {
            None => None,
            Some(category) => match self.raw.owner(&category) {
                Some(Owner::CategoryValue(value)) => self.raw.categories.get(value).map(Arc::clone),
                _ => {
                    let id = self.raw.nodes.get(at).map_or("", |node| node.id);
                    self.raw.unresolved(id, &category);
                    None
                }
            },
        };
        if let Some(node) = self.raw.nodes.get_mut(at) {
            node.text = label.unwrap_or_default();
        }
    }

    /// Puts the state of a data element in its text.
    fn data(&mut self, at: usize) {
        if let Some(node) = self.raw.nodes.get_mut(at)
            && let Kind::Data { state, .. } = &node.kind
        {
            node.text = data_text(&node.name, state);
        }
    }

    /// What starts the event at `at`, or comes of it, from all its definitions.
    fn trigger(&mut self, at: usize) {
        let Some(node) = self.raw.nodes.get_mut(at) else { return };
        if !matches!(node.kind, Kind::Event { .. }) {
            return;
        }
        let (id, definitions) = (node.id, std::mem::take(&mut node.event));
        let mut kinds = definitions.own;
        for named in &definitions.named {
            match self.raw.owner(named) {
                Some(Owner::Definition(kind)) => kinds.push(kind),
                _ => self.raw.unresolved(id, named),
            }
        }
        let found = match kinds.as_slice() {
            [] => Trigger::None,
            [one] => *one,
            _ if definitions.is_parallel => Trigger::ParallelMultiple,
            _ => Trigger::Multiple,
        };
        let Some(node) = self.raw.nodes.get_mut(at) else { return };
        if let Kind::Event { position, trigger } = &mut node.kind {
            *trigger = found;
            if node.leaves == Leaves::Position {
                // BPMN calls an intermediate event without a trigger one that throws, so that says nothing. One with a definition says that it does.
                if found == Trigger::None { *position = Position::Intermediate } else { node.leaves = Leaves::Nothing }
            }
        }
        // What an event of several is to wait for or bring about is all there is of it: its shape shows only that they are several.
        if kinds.len() > 1 {
            node.event.own = kinds;
        }
    }

    /// What `reference` names, as an end of a flow of the sort `sort`: `None` for what such a flow cannot be at. A front of the reader that found the owner itself has seen to the kind.
    fn thing(&self, reference: &Ref<'_>, sort: Sort) -> Option<Thing> {
        let thing = match self.raw.owner(reference)? {
            Owner::Node(at) => Thing::Node(at),
            Owner::Flow(at) => Thing::Flow(at),
            Owner::Participant(at) => Thing::Participant(at),
            Owner::Lane(at) => Thing::Lane(at),
            Owner::Point => Thing::Point,
            _ => return None,
        };
        if reference.found.is_some() {
            return Some(thing);
        }
        let origin = if let Thing::Node(at) = thing { self.raw.origin(at) } else { None };
        let is_step = matches!(origin, Some(Origin::Step | Origin::Boundary));
        let fits = match sort {
            Sort::Sequence(_) => is_step,
            Sort::Message => is_step || matches!(thing, Thing::Participant(_)),
            Sort::Association(_) => true,
            Sort::Data | Sort::Input { .. } | Sort::Output { .. } => holds_data(origin),
        };
        fits.then_some(thing)
    }

    /// Whether `reference`, an end of a flow of the sort `sort`, names data inside an activity or an event, which is there though no line can lead to it.
    fn is_inside(&self, reference: &Ref<'_>, sort: Sort) -> bool {
        matches!(sort, Sort::Input { .. } | Sort::Output { .. }) && self.raw.owner(reference) == Some(Owner::Data)
    }

    /// The sides of the flow at `at`. `None` when an end it needs is not there, which is counted.
    fn sides(&mut self, at: usize) -> Option<Sides> {
        let flow = self.raw.flows.get(at).filter(|flow| !flow.is_left_out)?;
        let (id, sort, sources, target) = (flow.id, flow.sort, flow.sources.clone(), flow.target);
        let mut sides = Sides::default();
        let mut is_whole = true;
        if let Sort::Output { owner } = sort {
            sides.from.push(Thing::Node(owner));
        } else {
            let mut missed = None;
            let mut is_lacking = false;
            for source in &sources {
                match self.thing(source, sort) {
                    Some(thing) => sides.from.push(thing),
                    None => {
                        is_lacking = true;
                        missed = Some(*source).filter(|source| !self.is_inside(source, sort)).or(missed);
                    }
                }
            }
            if let Some(missed) = missed {
                self.raw.unresolved(id, &missed);
            }
            is_whole = !is_lacking || !sides.from.is_empty();
        }
        if let Sort::Input { owner } = sort {
            sides.to.push(Thing::Node(owner));
        } else {
            let target = target.unwrap_or(Ref { id: None, found: None, attribute: "targetRef" });
            match self.thing(&target, sort) {
                Some(thing) => sides.to.push(thing),
                None => {
                    if !self.is_inside(&target, sort) {
                        self.raw.unresolved(id, &target);
                    }
                    is_whole = false;
                }
            }
        }
        is_whole.then_some(sides)
    }

    /// Which sequence flows are the usual way out of their source, and which depend on a condition.
    fn conditions(&mut self) {
        let usual: HashSet<(usize, usize)> = self
            .raw
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(at, node)| match self.raw.owner(node.default.as_ref()?)? {
                Owner::Flow(flow) => Some((at, flow)),
                _ => None,
            })
            .collect();
        let conditions = self.raw.flows.iter().zip(&self.sides).enumerate().map(|(at, (flow, sides))| {
            let Some(&Thing::Node(from)) = sides.as_ref().and_then(|sides| sides.from.first()) else { return Condition::None };
            let from_gateway = self.raw.nodes.get(from).is_some_and(|node| matches!(node.kind, Kind::Gateway(_)));
            match flow.sort {
                Sort::Sequence(_) if usual.contains(&(from, at)) => Condition::Default,
                Sort::Sequence(Condition::Default) => Condition::Default,
                Sort::Sequence(Condition::Expression) if !from_gateway => Condition::Expression,
                _ => Condition::None,
            }
        });
        self.conditions = conditions.collect();
    }

    /// Sorts the data associations by what they join.
    fn sort_carried(&mut self) {
        for (at, (flow, sides)) in self.raw.flows.iter().zip(&self.sides).enumerate() {
            let Some(sides) = sides else { continue };
            let (step, data, is_output) = match flow.sort {
                Sort::Input { owner } => (owner, sides.from.as_slice(), false),
                Sort::Output { owner } => (owner, sides.to.as_slice(), true),
                _ => continue,
            };
            for thing in data {
                if let Thing::Node(data) = thing {
                    self.carried.entry((step, *data, is_output)).or_default().push_back(at);
                }
            }
        }
    }

    /// Follows the categories of the flow nodes, data references and sequence flows, and the roles of the activities.
    fn tags(&mut self) {
        for at in 0..self.raw.nodes.len() {
            let Some(node) = self.raw.nodes.get_mut(at) else { continue };
            let (id, refs, roles) = (node.id, std::mem::take(&mut node.tags.category_refs), std::mem::take(&mut node.tags.role_refs));
            if refs.is_empty() && roles.is_empty() {
                continue;
            }
            let (categories, roles) = (self.categories(id, &refs), self.roles(id, &roles));
            if let Some(node) = self.raw.nodes.get_mut(at) {
                (node.tags.categories, node.tags.roles) = (categories, roles);
            }
        }
        for at in 0..self.raw.flows.len() {
            let Some(flow) = self.raw.flows.get_mut(at) else { continue };
            let (id, refs) = (flow.id, std::mem::take(&mut flow.tags.category_refs));
            if refs.is_empty() {
                continue;
            }
            let categories = self.categories(id, &refs);
            if let Some(flow) = self.raw.flows.get_mut(at) {
                flow.tags.categories = categories;
            }
        }
    }

    /// The labels of the category values that the element called `id` names, each once, apart at semicolons. One label is the value's own; a list of several is made, as long as room is left.
    fn categories(&mut self, id: &str, refs: &[Ref<'a>]) -> Arc<str> {
        let mut labels: Vec<Arc<str>> = Vec::new();
        let mut seen = HashSet::new();
        for reference in refs {
            let label = match self.raw.owner(reference) {
                Some(Owner::CategoryValue(value)) => self.raw.categories.get(value).map(Arc::clone),
                _ => {
                    self.raw.unresolved(id, reference);
                    None
                }
            };
            labels.extend(label.filter(|label| !label.is_empty() && seen.insert(Arc::clone(label))));
        }
        let Some(first) = labels.first() else { return Arc::default() };
        if labels.len() == 1 {
            return Arc::clone(first);
        }
        let mut joined = Gathered::new();
        for (at, label) in labels.iter().enumerate() {
            joined.push(if at == 0 { "" } else { "; " });
            joined.push(label);
            if joined.is_cut {
                break;
            }
        }
        let is_cut = joined.is_cut;
        let joined = joined.finish();
        let Some(left) = self.joined_left.checked_sub(joined.len()) else {
            self.raw.notes.add(class::TEXT_CUT, id);
            return Arc::clone(first);
        };
        self.joined_left = left;
        if is_cut {
            self.raw.notes.add(class::TEXT_CUT, id);
        }
        joined
    }

    /// The roles of the activity called `id` whose resources the file has, each resource once in a role, no more than [`MAX_ROLES_EACH`] in one.
    fn roles(&mut self, id: &str, named: &[RawRole<'a>]) -> Vec<Role> {
        let mut found = Vec::new();
        let mut held = HashSet::new();
        let mut in_role: HashMap<RoleKind, usize> = HashMap::new();
        let mut is_over = false;
        for role in named {
            let Some(Owner::Resource(resource)) = self.raw.owner(&role.reference) else {
                self.raw.unresolved(id, &role.reference);
                continue;
            };
            if held.contains(&(role.kind, resource)) {
                continue;
            }
            let count = in_role.entry(role.kind).or_default();
            if *count >= MAX_ROLES_EACH {
                is_over = true;
                continue;
            }
            *count = count.saturating_add(1);
            held.insert((role.kind, resource));
            found.push(Role { kind: role.kind, resource });
        }
        if is_over {
            self.raw.notes.add(class::NOT_CARRIED, &case(id, "resourceRef"));
        }
        found
    }

    fn participants(&mut self) {
        let mut shown = HashSet::new();
        for at in 0..self.raw.participants.len() {
            let Some((id, process, is_left_out)) = self.raw.participants.get(at).map(|one| (one.id, one.process, one.is_left_out)) else { continue };
            let found = match process.as_ref().map(|process| self.raw.owner(process)) {
                Some(Some(Owner::Process(process))) => Some(process),
                Some(_) => {
                    if let Some(process) = process {
                        self.raw.unresolved(id, &process);
                    }
                    None
                }
                None => None,
            };
            self.shows.push(found.filter(|process| !is_left_out && shown.insert(*process)));
        }
    }
}

impl Raw<'_> {
    pub(crate) fn owner(&self, reference: &Ref<'_>) -> Option<Owner> {
        reference.found.or_else(|| reference.id.and_then(|id| self.owners.get(id)).copied())
    }

    pub(crate) fn unresolved(&mut self, id: &str, reference: &Ref<'_>) {
        self.notes.add(class::REFERENCE_UNRESOLVED, &case(id, reference.attribute));
    }

    pub(crate) fn origin(&self, node: usize) -> Option<Origin> {
        self.nodes.get(node).map(|node| node.origin)
    }
}

impl RawNode<'_> {
    pub(crate) fn label(&self) -> Label {
        let (name, documentation, text) = (Arc::clone(&self.name), Arc::clone(&self.documentation), Arc::clone(&self.text));
        Label { id: self.id.into(), name, documentation, text, rows: Arc::clone(&self.rows) }
    }
}

/// Whether a node of this origin is something that data associations join.
pub(crate) fn holds_data(origin: Option<Origin>) -> bool {
    matches!(origin, Some(Origin::DataObject | Origin::DataObjectReference | Origin::ProcessData | Origin::DataStore | Origin::DataStoreReference))
}

/// The text of a data object: its name, and its state in brackets on the line below.
fn data_text(name: &str, state: &str) -> Arc<str> {
    match (name, state) {
        (name, "") => name.into(),
        ("", state) => format!("[{state}]").into(),
        (name, state) => format!("{name}\n[{state}]").into(),
    }
}

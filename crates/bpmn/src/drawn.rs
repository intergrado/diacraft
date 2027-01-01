//! What each page of the drawing holds: what its diagram shows, or, for a file with no diagram, every process the file has.

mod details;
mod ids;
mod open;
mod placed;
mod settings;

use std::collections::HashSet;
use std::sync::Arc;

use crate::bpsim::taken;
use crate::error::Error;
use crate::kept::tell;
use crate::limits::{MAX_LANES, MAX_LINKS, MAX_NODES, MAX_POOLS};
use crate::model::{Drawing, Expression, Form, Kind, Label, Lane, LinkKind, Look, Node, Place, Row, Settings};
use crate::notes::{case, class};
use crate::raw::{Format, Origin, Owner, RawDiagram, RawNode, Sort};
use crate::resolve::{Model, Thing};

/// What the pages made so far draw, and how much of it.
#[derive(Default)]
struct Shown {
    /// Everything some page draws, and everything that is not to be told of as missing.
    things: HashSet<Thing>,
    /// The processes whose notes a pool holds.
    described: HashSet<usize>,
    /// The processes whose notes a page holds. They stand in no pool, so the ids of a page do not ask of them.
    paged: HashSet<usize>,
    /// The collaborations whose notes a page holds.
    documented: HashSet<usize>,
    /// The message flows that some page draws with their envelope.
    enveloped: HashSet<usize>,
    /// The flows that a connector of some page stands for.
    lines: HashSet<usize>,
    nodes: usize,
    links: usize,
    pools: usize,
}

impl Shown {
    fn add_node(&mut self) -> Result<(), Error> {
        count(&mut self.nodes, 1, MAX_NODES, "shapes")
    }

    fn add_link(&mut self) -> Result<(), Error> {
        count(&mut self.links, 1, MAX_LINKS, "connectors")
    }

    fn add_pool(&mut self, lanes: usize) -> Result<(), Error> {
        if lanes > MAX_LANES {
            return Err(Error::too_large(format!("a pool has more than {MAX_LANES} lanes")));
        }
        count(&mut self.pools, 1, MAX_POOLS, "pools")
    }

    /// Refuses `more` pools than there is room for, before any of them is made.
    fn check_pools(&self, more: usize) -> Result<(), Error> {
        let mut pools = self.pools;
        count(&mut pools, more, MAX_POOLS, "pools")
    }
}

impl Model<'_> {
    /// The shape of the node at `at`, placed at `place`.
    fn shape(&self, at: usize, place: Place) -> Option<Node> {
        let node = self.raw.nodes.get(at)?;
        let (label, kind, leaves) = (node.label(), node.kind.clone(), node.leaves);
        let (triggers, object) = (node.event.own.clone(), self.object_id(node));
        let calls = self.called_process(node);
        Some(Node {
            label,
            kind,
            leaves,
            triggers,
            object,
            is_expanded: false,
            has_marker: node.has_marker,
            place,
            attached: None,
            inside: None,
            number: at,
            calls,
            look: Look::default(),
            label_place: None,
            is_label_left: false,
            text_size: None,
            categories: Arc::clone(&node.tags.categories),
            roles: node.tags.roles.clone(),
            settings: Settings::default(),
        })
    }

    /// The process that the call activity `node` calls, when its `calledElement` names one of the file.
    fn called_process(&self, node: &RawNode<'_>) -> Option<usize> {
        if !matches!(node.kind, Kind::Activity { form: Form::CallOfProcess, .. }) {
            return None;
        }
        match self.raw.owner(node.refers.as_ref()?)? {
            Owner::Process(at) => Some(at),
            _ => None,
        }
    }

    /// The element of the file that the plane of `diagram` names, by its number.
    fn plane_element(&self, diagram: &RawDiagram<'_>) -> Option<usize> {
        match self.raw.owner(diagram.plane.as_ref()?)? {
            Owner::Node(at) => Some(at),
            _ => None,
        }
    }

    /// The process that the plane of `diagram` names, by its number.
    fn plane_process(&self, diagram: &RawDiagram<'_>) -> Option<usize> {
        match self.raw.owner(diagram.plane.as_ref()?)? {
            Owner::Process(at) => Some(at),
            _ => None,
        }
    }

    /// The processes whose elements the shapes of `diagram` name, in order, each once: a participant shows its process, a lane and a step stand in theirs. What stands inside a
    /// sub-process shows none. A diagram without a shape shows the process that its plane names: a call leads there as it does once something is drawn.
    fn processes_shown(&self, diagram: &RawDiagram<'_>) -> Vec<usize> {
        if diagram.shapes.is_empty() {
            return self.plane_process(diagram).into_iter().collect();
        }
        let of = |thing: Thing| match thing {
            Thing::Participant(at) => self.shows.get(at).copied().flatten(),
            Thing::Lane(at) => self.raw.lanes.get(at).map(|lane| lane.process),
            Thing::Node(at) => self.raw.nodes.get(at).filter(|node| node.inside.parent.is_none()).and_then(|node| node.inside.process),
            _ => None,
        };
        let shapes = diagram.shapes.iter().filter_map(|shape| placed::thing(self.raw.owner(shape.of.as_ref()?)));
        let mut found: Vec<usize> = shapes.filter_map(of).collect();
        found.sort_unstable();
        found.dedup();
        found
    }

    /// The connector of the flow at `at`, with no ends yet, and the labels of its categories.
    fn link(&self, at: usize) -> Option<(Label, LinkKind, Option<Expression>, Arc<str>)> {
        let flow = self.raw.flows.get(at)?;
        let kind = match flow.sort {
            Sort::Sequence(_) => LinkKind::Sequence(self.conditions.get(at).copied()?),
            Sort::Message => LinkKind::Message,
            Sort::Association(direction) => LinkKind::Association(direction),
            Sort::Data | Sort::Input { .. } | Sort::Output { .. } => LinkKind::Data,
        };
        Some((label(flow.id, &flow.name, &flow.documentation, &flow.rows), kind, flow.condition.clone(), Arc::clone(&flow.tags.categories)))
    }

    fn lane(&self, at: usize, thickness: f64) -> Option<Lane> {
        let lane = self.raw.lanes.get(at)?;
        let label = label(lane.id, &lane.name, &lane.documentation, &lane.rows);
        Some(Lane { label, thickness, ..Lane::default() })
    }

    fn participant(&self, at: usize) -> Option<(Label, bool)> {
        let one = self.raw.participants.get(at)?;
        Some((label(one.id, &one.name, &one.documentation, &one.rows), one.many))
    }

    /// The label of a pool made for the process at `at`, which no participant shows. It is counted. The id is the process's, so the pool has none.
    fn pool_of_process(&mut self, at: usize, shown: &mut Shown) -> Option<Label> {
        let process = self.raw.processes.get(at)?;
        let label = label("", &process.name, &process.documentation, &Arc::default());
        self.raw.notes.add(class::POOL_ADDED, process.id);
        shown.described.insert(at);
        Some(label)
    }

    /// The name of the process at `at` and whether it says Public or Private, for the frame of its pool.
    fn process_said(&self, at: Option<usize>) -> (Arc<str>, Option<bool>) {
        at.and_then(|at| self.raw.processes.get(at)).map(|process| (Arc::clone(&process.name), process.is_public)).unwrap_or_default()
    }

    /// The notes of what the plane of `diagram` names, which are its page's: of its process, its collaboration or, for the page of a sub-process, the diagram's own.
    fn plane_documentation(&self, diagram: &RawDiagram<'_>, shown: &mut Shown) -> Arc<str> {
        let plane = diagram.plane.as_ref();
        match plane.and_then(|plane| self.raw.owner(plane)) {
            Some(Owner::Process(at)) => {
                shown.paged.insert(at);
                self.raw.processes.get(at).map(|process| Arc::clone(&process.documentation)).unwrap_or_default()
            }
            Some(Owner::Collaboration) => {
                let id = plane.and_then(|plane| plane.id);
                let found = self.raw.collaborations.iter().enumerate().find(|(_, one)| Some(one.id) == id);
                found.map_or_else(Arc::default, |(at, one)| {
                    shown.documented.insert(at);
                    Arc::clone(&one.documentation)
                })
            }
            Some(Owner::Node(_)) => Arc::clone(&diagram.documentation),
            _ => Arc::default(),
        }
    }

    /// Counts the boundary event at `at`, which is drawn and whose activity is not on its page, so that nothing attaches it.
    fn tell_boundary(&mut self, at: usize) {
        if self.raw.origin(at) == Some(Origin::Boundary) {
            let id = self.raw.nodes.get(at).map_or("", |node| node.id);
            self.raw.notes.add(class::BOUNDARY_UNATTACHED, id);
        }
    }

    /// Counts the sources of the data association at `at` past the one it is drawn from, when `drawn` of them are on the page.
    fn tell_sources(&mut self, at: usize, drawn: usize) {
        let Some(flow) = self.raw.flows.get(at) else { return };
        if drawn > 1 && matches!(flow.sort, Sort::Input { .. }) {
            self.raw.notes.add(class::DATA_ASSOCIATION_EXTRA_SOURCES, flow.id);
        }
    }
}

/// The label of an element whose shape shows its name.
fn label(id: &str, name: &Arc<str>, documentation: &Arc<str>, rows: &Arc<[Row]>) -> Label {
    let [name, text] = [Arc::clone(name), Arc::clone(name)];
    Label { id: id.into(), name, documentation: Arc::clone(documentation), text, rows: Arc::clone(rows) }
}

/// Refuses more than `most` of `what` on all pages together.
fn count(held: &mut usize, more: usize, most: usize, what: &str) -> Result<(), Error> {
    *held = held.saturating_add(more);
    if *held > most { Err(Error::too_large(format!("the drawing would hold more than {most} {what}"))) } else { Ok(()) }
}

/// The pages of `model`.
pub(crate) fn pages(mut model: Model<'_>) -> Result<Drawing, Error> {
    let mut shown = Shown::default();
    model.raw.kept.settle();
    let mut pages = placed::pages(&mut model, &mut shown)?;
    // A diagram that makes no page says nothing of where the rest stands.
    let has_diagrams = !pages.is_empty();
    if !has_diagrams {
        pages.push(open::page(&mut model, &mut shown, None)?);
    }
    tell_missing(&mut model, &shown, has_diagrams);
    pass_over_unshown(&mut model, &shown);
    model.give_nodes(&mut pages, &shown);
    let mut drawing = ids::kept(&mut model.raw, pages);
    model.raw.kept.finish(&mut drawing);
    model.raw.kept.check()?;
    tell(&model.raw.kept, &mut drawing);
    drawing.simulation = taken(&mut model.raw, &mut drawing.notes);
    Ok(drawing)
}

/// Counts what no page draws, and the notes of processes and collaborations that nothing drawn holds, white space alone being none. What a file of BPMN has as a detail of
/// something else is none of it: a message, a data object that no reference names, the inputs and outputs of a process and a data association.
fn tell_missing(model: &mut Model<'_>, shown: &Shown, has_diagrams: bool) {
    let is_missing = |thing: Thing| !shown.things.contains(&thing);
    let has_details = model.raw.format == Format::Bpmn;
    let mut ids: Vec<&str> = Vec::new();
    for (at, node) in model.raw.nodes.iter().enumerate() {
        let is_shown_by_itself = match node.origin {
            // A data object is shown by the references to it, and a data store of the whole file by those to it.
            Origin::DataObject => !model.referred.contains(&at),
            Origin::DataStore => false,
            // A diagram shows the events that bring a message, seldom the message.
            Origin::Message => !has_diagrams,
            _ => true,
        };
        let is_detail = has_details && matches!(node.origin, Origin::DataObject | Origin::Message | Origin::ProcessData);
        if is_shown_by_itself && !is_detail && !node.is_left_out && is_missing(Thing::Node(at)) {
            ids.push(node.id);
        }
    }
    let participants = model.raw.participants.iter().enumerate();
    ids.extend(participants.filter(|(at, one)| !one.is_left_out && is_missing(Thing::Participant(*at))).map(|(_, one)| one.id));
    let lanes = model.raw.lanes.iter().enumerate();
    ids.extend(lanes.filter(|(at, lane)| !lane.is_left_out && is_missing(Thing::Lane(*at))).map(|(_, lane)| lane.id));
    let is_detail = |sort: Sort| has_details && matches!(sort, Sort::Input { .. } | Sort::Output { .. });
    let flows = model.raw.flows.iter().zip(&model.sides).enumerate().filter(|(_, (flow, sides))| sides.is_some() && !is_detail(flow.sort));
    ids.extend(flows.filter(|(at, _)| is_missing(Thing::Flow(*at))).map(|(_, (flow, _))| flow.id));
    for id in ids {
        model.raw.notes.add(class::NOT_DEPICTED, id);
    }
    for (at, process) in model.raw.processes.iter().enumerate() {
        let is_held = shown.described.contains(&at) || shown.paged.contains(&at) || model.raw.kept.is_offered(&process.settings);
        if !process.documentation.trim().is_empty() && !is_held {
            model.raw.notes.add(class::NOT_CARRIED, &case(process.id, "documentation"));
        }
    }
    for (at, collaboration) in model.raw.collaborations.iter().enumerate() {
        let is_held = shown.documented.contains(&at) || model.raw.kept.is_offered(&collaboration.settings);
        if !collaboration.documentation.trim().is_empty() && !is_held {
            model.raw.notes.add(class::NOT_CARRIED, &case(collaboration.id, "documentation"));
        }
    }
}

/// Counts in silence each data store of a BPMN file that no reference and no shape shows: it has no home in the drawing, and nothing told of it.
fn pass_over_unshown(model: &mut Model<'_>, shown: &Shown) {
    if model.raw.format != Format::Bpmn {
        return;
    }
    let is_unshown = |(at, node): &(usize, &RawNode<'_>)| {
        node.origin == Origin::DataStore && !model.referred.contains(at) && !shown.things.contains(&Thing::Node(*at))
    };
    let found = model.raw.nodes.iter().enumerate().filter(is_unshown).count();
    model.raw.passed_over = model.raw.passed_over.saturating_add(u64::try_from(found).unwrap_or(u64::MAX));
}

/// Whether a node is a step of a sequence, which a pool's columns hold.
fn is_step(kind: &Kind) -> bool {
    matches!(kind, Kind::Activity { .. } | Kind::Event { .. } | Kind::Gateway(_))
}

/// Whether the connector of a flow of the sort `sort` has a point of its own that holds glue.
fn has_own_point(sort: Sort) -> bool {
    matches!(sort, Sort::Sequence(_) | Sort::Message)
}

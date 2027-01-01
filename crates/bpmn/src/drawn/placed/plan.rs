//! What one diagram shows, sorted into pools, shapes and connectors before anything is placed.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use super::expanded::Expanded;
use super::names::is_left;
use super::stacking::{Stacked, containers_first};
use super::{Enclosure, Shown, place, thing};
use crate::drawn::has_own_point;
use crate::error::Error;
use crate::geometry::{Extent, Scale, units_per_inch};
use crate::limits::MAX_SUB_PROCESS_DEPTH;
use crate::model::{Direction, End, Envelope, Form, Kind, Label, Link, LinkKind, Of, Page, Position};
use crate::notes::class;
use crate::raw::{Drawn, Origin, Owner, RawDiagram, RawEdge, RawNode, RawShape, Ref, Sort, Source};
use crate::resolve::{Model, Thing, holds_data};

/// The end of the id that DiaCraft gives an edge, after the id of what it shows.
const EDGE_END: &str = "_di";

/// A connector of the page: what it shows, its edge and its two ends.
struct Drawable<'d, 'a> {
    shows: Shows,
    edge: &'d RawEdge<'a>,
    from: End,
    to: End,
}

/// What a connector shows.
enum Shows {
    /// The flow at this place in the file's list, with the envelope that stands on it.
    Flow(usize, Option<Envelope>),
    /// Data on a sequence flow. The edge says all there is of it, for the model has no element for the line, but two data associations: those at these places in the file's list, each
    /// with the part of the line's settings that it holds.
    Data(Vec<(usize, Of)>),
}

/// Data on a sequence flow, as its edge names the two.
struct OnFlow {
    data: usize,
    flow: usize,
    /// Whether the edge starts at the data.
    is_from_data: bool,
}

/// What one diagram shows, sorted into pools, shapes and connectors before anything is placed.
pub(super) struct Plan<'d, 'a, 'm> {
    diagram: &'d RawDiagram<'a>,
    pub(super) diagrams: &'d [RawDiagram<'a>],
    pub(super) model: &'m mut Model<'a>,
    participants: Vec<(usize, &'d RawShape<'a>)>,
    /// The lanes of each process, in the order the processes are met.
    lanes: Vec<(usize, Vec<(usize, &'d RawShape<'a>)>)>,
    nodes: Vec<(usize, &'d RawShape<'a>)>,
    ends: HashMap<Thing, End>,
    /// Which sub-processes of the diagram are expanded.
    expanded: Expanded,
    /// The flows of the page with a point of their own, each with the place of its edge in the plane. Known once every flow between shapes is sorted.
    points: HashMap<usize, usize>,
}

/// The connectors of a page by the place of their edges in the plane.
type Drawables<'d, 'a> = BTreeMap<usize, Drawable<'d, 'a>>;

impl<'d, 'a, 'm> Plan<'d, 'a, 'm> {
    pub(super) fn new(diagram: &'d RawDiagram<'a>, diagrams: &'d [RawDiagram<'a>], model: &'m mut Model<'a>) -> Plan<'d, 'a, 'm> {
        let (ends, points, expanded) = (HashMap::new(), HashMap::new(), Expanded::by(diagram, model));
        Plan { diagram, diagrams, model, participants: Vec::new(), lanes: Vec::new(), nodes: Vec::new(), ends, expanded, points }
    }

    pub(super) fn page(mut self, shown: &mut Shown) -> Result<Page, Error> {
        let (units, resolution) = self.units();
        self.sort_shapes(shown)?;
        let pools = self.sort_pools(shown)?;
        let links = self.sort_edges(shown)?;
        let mut extent = Extent::default();
        for shape in self.participants.iter().chain(self.lanes.iter().flat_map(|(_, lanes)| lanes)).map(|(_, shape)| *shape) {
            shape.bounds.valid().iter().chain(&shape.label).for_each(|bounds| extent.take_box(bounds));
        }
        let left: Vec<bool> = self.nodes.iter().map(|(at, shape)| self.is_label_left(*at, shape)).collect();
        for ((_, shape), is_left) in self.nodes.iter().zip(&left) {
            shape.bounds.valid().iter().chain(shape.label.iter().filter(|_| !is_left)).for_each(|bounds| extent.take_box(bounds));
        }
        pools.iter().filter_map(|pool| pool.whole(units)).for_each(|bounds| extent.take_box(&bounds));
        for link in &links {
            link.edge.points.iter().for_each(|point| extent.take(*point));
            link.edge.label.iter().for_each(|bounds| extent.take_box(bounds));
        }
        let own = self.diagram.page;
        let scale = own.map_or_else(|| Scale::new(&extent, units), |page| Scale::of_page(&page, units));
        let has_place = own.is_some() || extent != Extent::default();
        let pools = pools.into_iter().map(|pool| pool.placed(self.model, (&scale, units), shown)).collect();
        let holders: Vec<_> =
            self.nodes.iter().map(|(at, shape)| (self.host_of(*at).or_else(|| self.edge_of(*at, shape)), self.holder_of(*at))).collect();
        let nodes = self.nodes.iter().zip(holders).zip(left).filter_map(|(((at, shape), holders), is_label_left)| {
            let mut node = self.model.shape(*at, place(shape, &scale))?;
            (node.attached, node.inside) = holders;
            node.is_expanded = self.expanded.is(*at, shape);
            node.has_marker |= shape.has_marker;
            node.look = shape.look;
            node.label_place = shape.label.map(|bounds| scale.frame(&bounds));
            node.is_label_left = is_label_left;
            if is_label_left && !node.label.text.is_empty() {
                self.model.raw.notes.add(class::LABEL_PLACE_LEFT, shape.id);
            }
            node.text_size = scale.text_size(shape.text_size);
            node.settings = self.model.node_settings(*at, Some(*shape));
            Some(node)
        });
        let nodes = nodes.collect();
        let flow = |link: &Drawable<'_, '_>| if let Shows::Flow(flow, _) = link.shows { Some(Thing::Flow(flow)) } else { None };
        let flows: Vec<Thing> = links.iter().filter_map(flow).collect();
        let links = links.into_iter().filter_map(|link| self.link(link, &scale)).collect();
        let size = has_place.then(|| scale.page());
        let origin = (has_place && !self.is_worked()).then(|| scale.origin());
        let (diagram, plane) = (self.diagram, self.diagram.plane.as_ref());
        let drawn = self.ends.keys().chain(&flows).copied();
        let stands = self.model.stands(plane, drawn, shown);
        let ids = self.model.page_ids(diagram.id, stands);
        let settings = self.model.page_settings(Some(diagram), stands, shown);
        let rows = plane.and_then(|plane| self.model.raw.page_rows.get(plane.id?)).map(Arc::clone).unwrap_or_default();
        let (name, process) = (diagram.name.to_string(), stands.process);
        Ok(Page { name, size, origin, resolution, ids, process, rows, pools, nodes, links, settings, ..Page::default() })
    }

    /// Whether the name of the node at `at`, whose shape is `shape`, is not put at its bounds.
    fn is_label_left(&self, at: usize, shape: &RawShape<'_>) -> bool {
        let kind = self.model.raw.nodes.get(at).map(|node| &node.kind);
        let bounds = shape.bounds.valid().zip(shape.label.as_ref());
        kind.zip(bounds).is_some_and(|(kind, (figure, label))| is_left(kind, &figure, label))
    }

    /// The units in an inch, and the note that says which. The second is the file's own number, when it is the one that is used.
    fn units(&mut self) -> (f64, Option<f64>) {
        let notes = &mut self.model.raw.notes;
        let written = match self.diagram.source {
            Source::Worked(units) => return (units, None),
            Source::Written(written) => written,
            Source::Open => None,
        };
        let Some(written) = written else {
            let units = units_per_inch(None);
            notes.add(class::UNITS_USED, &format!("{units}: no resolution"));
            return (units, None);
        };
        let said: Option<f64> = written.trim().parse().ok();
        let units = units_per_inch(said);
        if said == Some(units) {
            notes.add(class::UNITS_USED, &format!("{units}: resolution"));
        } else {
            notes.add(class::UNITS_USED, &format!("{units}: resolution not usable"));
            notes.add(class::RESOLUTION_IGNORED, &written.chars().take(30).collect::<String>());
        }
        (units, said.filter(|said| *said == units))
    }

    /// Sorts the shapes by what they show, in the order of the plane, and counts those that show nothing or a thing twice.
    fn sort_shapes(&mut self, shown: &mut Shown) -> Result<(), Error> {
        let mut seen = HashSet::new();
        let diagram = self.diagram;
        // The shapes that no earlier page shows, in the order of the plane.
        let mut first = Vec::new();
        for shape in &diagram.shapes {
            let owner = shape.of.as_ref().and_then(|of| self.model.raw.owner(of));
            if owner == Some(Owner::Dropped) {
                continue;
            }
            let Some(thing) = thing(owner).filter(|thing| !matches!(thing, Thing::Flow(_))) else {
                self.unresolved(shape.id, shape.of.as_ref());
                continue;
            };
            let id = shape.of.and_then(|of| of.id).unwrap_or_default();
            if !seen.insert(thing) {
                self.model.raw.notes.add(class::DEPICTED_TWICE, id);
                continue;
            }
            if shape.bounds.valid().is_none() && !self.is_worked() {
                self.model.raw.notes.add(class::BOUNDS_INVALID, id);
            }
            match thing {
                Thing::Participant(at) => self.participants.push((at, shape)),
                Thing::Lane(at) => self.add_lane(at, shape),
                Thing::Node(at) => {
                    shown.add_node()?;
                    if !shown.things.contains(&thing) {
                        first.push(at);
                    }
                    self.nodes.push((at, shape));
                }
                Thing::Flow(_) | Thing::Point => {}
            }
            // Each participant is a pool, and so is each process whose lanes are shown. What is in one is looked for among all of them, so too many are refused at the first that is.
            shown.check_pools(self.participants.len().max(self.lanes.len()))?;
            shown.things.insert(thing);
        }
        self.bring_forward();
        self.end_on_nodes();
        self.containers_first();
        self.end_on_nodes();
        for at in first {
            if self.host_of(at).is_none() {
                self.model.tell_boundary(at);
            }
        }
        Ok(())
    }

    /// Says for each node of the page where it stands in the list.
    fn end_on_nodes(&mut self) {
        for (place, (at, _)) in self.nodes.iter().enumerate() {
            self.ends.insert(Thing::Node(*at), End::Node(place));
        }
    }

    /// Puts each open call activity and each expanded sub-process before what lies in it, so that it is behind.
    fn containers_first(&mut self) {
        let stacked: Vec<Stacked> = self
            .nodes
            .iter()
            .map(|(at, shape)| {
                let kind = self.model.raw.nodes.get(*at).map(|node| &node.kind);
                let is_call = matches!(kind, Some(Kind::Activity { form: Form::CallOfTask(_) | Form::CallOfProcess, .. }));
                Stacked { bounds: shape.bounds.valid(), holder: self.holder_of(*at), is_open_call: is_call && self.expanded.is(*at, shape) }
            })
            .collect();
        let (order, _) = containers_first(&stacked);
        self.nodes = order.iter().filter_map(|place| self.nodes.get(*place).copied()).collect();
    }

    /// The place on the page of the activity that the node at `at` is attached to, when the page shows that one.
    fn host_of(&self, at: usize) -> Option<usize> {
        let activity = self.model.attached.get(at).copied().flatten()?;
        if let Some(End::Node(place)) = self.ends.get(&Thing::Node(activity)) { Some(*place) } else { None }
    }

    /// The place on the page of the expanded sub-process that holds the node at `at` in the model. The innermost sub-process that the page shows says it: one that is drawn closed
    /// holds nothing here. One that the page does not show is passed over, so that what it holds stands in what holds it.
    fn holder_of(&self, at: usize) -> Option<usize> {
        let parent = |at: usize| self.model.raw.nodes.get(at).and_then(|node| node.inside.parent);
        let mut around = std::iter::successors(parent(at), |holder| parent(*holder)).take(MAX_SUB_PROCESS_DEPTH);
        let shown = around.find_map(|holder| self.ends.get(&Thing::Node(holder)))?;
        let End::Node(place) = *shown else { return None };
        self.nodes.get(place).filter(|(at, shape)| self.expanded.is(*at, shape)).map(|_| place)
    }

    /// The place on the page of the expanded sub-process that holds the start or end event at `at` and has it on its edge: the outline of the one runs through the middle of the other,
    /// to within a quarter of the event's size. No element of BPMN says it, so the diagram does.
    fn edge_of(&self, at: usize, event: &RawShape<'_>) -> Option<usize> {
        let Kind::Event { position: Position::Start | Position::StartNonInterrupting | Position::End, .. } = self.model.raw.nodes.get(at)?.kind
        else {
            return None;
        };
        let holder = self.holder_of(at)?;
        let (event, round) = (event.bounds.valid()?, self.nodes.get(holder)?.1.bounds.valid()?);
        let (x, y) = (event.x + event.width / 2.0 - round.x, event.y + event.height / 2.0 - round.y);
        let near = event.width.min(event.height) / 4.0;
        // How far the middle is inside the outline, which is less than nothing for one that is outside.
        let inside = x.min(round.width - x).min(y).min(round.height - y);
        (inside.abs() <= near).then_some(holder)
    }

    /// Whether the front of the reader worked the places out, and has told what is wrong with the file's.
    fn is_worked(&self) -> bool {
        matches!(self.diagram.source, Source::Worked(_))
    }

    fn unresolved(&mut self, id: &str, of: Option<&Ref<'_>>) {
        let case = if id.is_empty() { of.and_then(|of| of.id).unwrap_or_default() } else { id };
        self.model.raw.notes.add(class::DI_UNRESOLVED, case);
    }

    fn add_lane(&mut self, at: usize, shape: &'d RawShape<'a>) {
        let Some(process) = self.model.raw.lanes.get(at).map(|lane| lane.process) else { return };
        match self.lanes.iter_mut().find(|(of, _)| *of == process) {
            Some((_, lanes)) => lanes.push((at, shape)),
            None => self.lanes.push((process, vec![(at, shape)])),
        }
    }

    /// Puts a boundary event that the plane lists before its activity right after it, so that it is in front.
    fn bring_forward(&mut self) {
        let places: HashMap<usize, usize> = self.nodes.iter().enumerate().map(|(place, (at, _))| (*at, place)).collect();
        let mut order: Vec<(usize, bool, usize)> = Vec::with_capacity(self.nodes.len());
        for (place, (at, _)) in self.nodes.iter().enumerate() {
            let activity = self.model.attached.get(*at).copied().flatten().and_then(|activity| places.get(&activity)).copied();
            order.push(activity.filter(|activity| *activity > place).map_or((place, false, place), |activity| (activity, true, place)));
        }
        order.sort_unstable();
        self.nodes = order.iter().filter_map(|(_, _, place)| self.nodes.get(*place).copied()).collect();
    }

    /// The pools: those of the participants shown, then one for each process whose lanes are shown without one.
    fn sort_pools(&mut self, shown: &mut Shown) -> Result<Vec<Enclosure<'d, 'a>>, Error> {
        let mut lanes = std::mem::take(&mut self.lanes);
        let mut pools: Vec<Enclosure<'d, 'a>> = Vec::new();
        for (at, shape) in &self.participants {
            let process = self.model.shows.get(*at).copied().flatten();
            let own = lanes.iter().position(|(of, _)| Some(*of) == process).map(|place| lanes.remove(place).1).unwrap_or_default();
            let Some((label, many)) = self.model.participant(*at) else { continue };
            self.ends.insert(Thing::Participant(*at), End::Pool(pools.len()));
            pools.push(Enclosure { label, participant: Some(*at), process, many, is_vertical: shape.is_vertical, shape: Some(*shape), lanes: own });
        }
        for (process, own) in lanes {
            let Some(label) = self.model.pool_of_process(process, shown) else { continue };
            // No pool says which way the lanes lie, so the first of them does.
            let is_vertical = own.first().is_some_and(|(_, shape)| shape.is_vertical);
            pools.push(Enclosure { label, participant: None, process: Some(process), many: false, is_vertical, shape: None, lanes: own });
        }
        for (place, pool) in pools.iter_mut().enumerate() {
            let is_vertical = pool.is_vertical;
            pool.lanes.sort_by(|(_, one), (_, other)| along(one, is_vertical).total_cmp(&along(other, is_vertical)));
            shown.add_pool(pool.lanes.len())?;
            for (lane, (at, _)) in pool.lanes.iter().enumerate() {
                self.ends.insert(Thing::Lane(*at), End::Lane { pool: place, lane });
            }
        }
        // The pools are put back for the extent, which their shapes are in.
        self.lanes = pools.iter().map(|pool| (0, pool.lanes.clone())).collect();
        Ok(pools)
    }

    /// Sorts the edges whose flow and whose two ends are on the page, and counts those that show nothing or a flow twice. A line that ends on a flow waits until the flows of the page
    /// are sorted, for the edge of its flow may come after it.
    fn sort_edges(&mut self, shown: &mut Shown) -> Result<Vec<Drawable<'d, 'a>>, Error> {
        // The flows that the plane shows, each by the place of its first edge.
        let mut seen: HashMap<usize, usize> = HashMap::new();
        let mut links = Drawables::new();
        let (mut waiting, mut on_data) = (Vec::new(), Vec::new());
        let diagram = self.diagram;
        for (place, edge) in diagram.edges.iter().enumerate() {
            let owner = edge.of.as_ref().and_then(|of| self.model.raw.owner(of));
            match owner {
                Some(Owner::Flow(flow)) => {
                    let id = edge.of.and_then(|of| of.id).unwrap_or_default();
                    let Entry::Vacant(free) = seen.entry(flow) else {
                        self.model.raw.notes.add(class::DEPICTED_TWICE, id);
                        continue;
                    };
                    free.insert(place);
                    if self.ends_on_a_flow(flow, edge) {
                        waiting.push((place, edge, flow));
                    } else if let Some(link) = self.flow(flow, edge, shown)? {
                        links.insert(place, link);
                    }
                }
                Some(Owner::Dropped) => {}
                _ if edge.of.is_none() => match self.on_flow(edge) {
                    Some(on) => on_data.push((place, edge, on)),
                    None if self.joins_an_edge(edge) => self.lose(),
                    None => self.unresolved(edge.id, None),
                },
                _ => self.unresolved(edge.id, edge.of.as_ref()),
            }
        }
        self.points = seen.into_iter().filter(|(flow, place)| links.contains_key(place) && self.has_point(*flow)).collect();
        for (place, edge, flow) in waiting {
            if let Some(link) = self.flow(flow, edge, shown)? {
                links.insert(place, link);
            }
        }
        for (place, edge, on) in on_data {
            let flow = self.points.get(&on.flow).copied();
            match flow.zip(self.ends.get(&Thing::Node(on.data)).copied()) {
                Some((flow, data)) => {
                    let link = self.data(edge, &on, (data, End::Flow(flow)), shown)?;
                    links.insert(place, link);
                }
                None => self.lose(),
            }
        }
        Ok(in_order(links))
    }

    /// Counts data on a flow that is not drawn.
    fn lose(&mut self) {
        self.model.raw.notes.add(class::NOT_CARRIED, "data association to a sequence flow");
    }

    /// The connector of the flow at `flow`, which `edge` shows. `None` for one that is not drawn.
    fn flow(&mut self, flow: usize, edge: &'d RawEdge<'a>, shown: &mut Shown) -> Result<Option<Drawable<'d, 'a>>, Error> {
        let id = edge.of.and_then(|of| of.id).unwrap_or_default();
        let Some((from, to)) = self.ends_of(flow, edge) else { return Ok(None) };
        let free = [from, to].iter().filter(|end| **end == End::Free).count();
        self.tell_path(edge, id);
        // An end at nothing that holds glue is where the path ends, so a flow with neither has no place.
        if free > 0 && edge.points.len() < 2 {
            return Ok(None);
        }
        for _ in 0..free.saturating_sub(self.points_of(flow)) {
            self.model.raw.notes.add(class::END_UNGLUED, id);
        }
        shown.add_link()?;
        shown.things.insert(Thing::Flow(flow));
        shown.lines.insert(flow);
        let envelope = self.envelope(flow, edge, shown);
        Ok(Some(Drawable { shows: Shows::Flow(flow, envelope), edge, from, to }))
    }

    /// Counts an edge whose path is none, or lacks a point.
    fn tell_path(&mut self, edge: &RawEdge<'_>, id: &str) {
        if (edge.points.len() < 2 || !edge.is_whole) && !self.is_worked() {
            self.model.raw.notes.add(class::EDGE_PATH_INVALID, id);
        }
    }

    /// The envelope that `edge` asks for on the message flow at `flow`: the message that the flow names. BPMN has none on another flow.
    fn envelope(&mut self, flow: usize, edge: &RawEdge<'_>, shown: &mut Shown) -> Option<Envelope> {
        let is_initiating = edge.envelope?;
        let (id, message) = self.model.raw.flows.get(flow).filter(|flow| flow.sort == Sort::Message).map(|flow| (flow.id, flow.message))?;
        let is_first = shown.enveloped.insert(flow);
        let named = message.as_ref().and_then(|message| self.model.raw.owner(message));
        let (label, settings) = match named {
            Some(Owner::Node(at)) if self.model.raw.origin(at) == Some(Origin::Message) => {
                shown.things.insert(Thing::Node(at));
                let settings = self.model.node_settings(at, None);
                (self.model.raw.nodes.get(at).map(RawNode::label).unwrap_or_default(), self.model.message_details(at, settings))
            }
            _ => {
                // A flow that two diagrams show is told of once.
                if let Some(message) = message.filter(|_| is_first) {
                    self.model.raw.unresolved(id, &message);
                }
                Default::default()
            }
        };
        Some(Envelope { label, is_initiating, settings })
    }

    /// What `edge`, which shows no element, joins when that is a data element and the edge of a sequence flow. `None` for any other edge.
    fn on_flow(&self, edge: &RawEdge<'_>) -> Option<OnFlow> {
        let (from, to) = (self.drawn_thing(edge.from?)?, self.drawn_thing(edge.to?)?);
        let (data, flow, is_from_data) = match (from, to) {
            (Thing::Node(data), Thing::Flow(flow)) => (data, flow, true),
            (Thing::Flow(flow), Thing::Node(data)) => (data, flow, false),
            _ => return None,
        };
        let is_sequence = self.model.raw.flows.get(flow).is_some_and(|flow| matches!(flow.sort, Sort::Sequence(_)));
        (is_sequence && holds_data(self.model.raw.origin(data))).then_some(OnFlow { data, flow, is_from_data })
    }

    /// The connector of data on a flow: `edge`, between the shape of the data and the own point of the flow. The two data associations that it stands for are not told as missing: the one that
    /// brings the data out of the flow's source, and the one that takes it into the flow's target.
    fn data(&mut self, edge: &'d RawEdge<'a>, on: &OnFlow, (data, flow): (End, End), shown: &mut Shown) -> Result<Drawable<'d, 'a>, Error> {
        self.tell_path(edge, data_id(edge));
        shown.add_link()?;
        let sides = self.model.sides.get(on.flow).and_then(Option::as_ref);
        let steps = sides.map(|sides| [(sides.from.first(), true), (sides.to.first(), false)]).unwrap_or_default();
        let keys = steps.map(|(step, is_output)| if let Some(Thing::Node(step)) = step { Some((*step, on.data, is_output)) } else { None });
        let mut stood = Vec::new();
        for key in keys.into_iter().flatten() {
            let Some(carried) = self.model.carried.get_mut(&key) else { continue };
            // Each association is looked at once, however many edges stand for one like it.
            while let Some(association) = carried.pop_front() {
                if shown.things.insert(Thing::Flow(association)) {
                    shown.lines.insert(association);
                    self.model.stood.insert(key, association);
                    break;
                }
            }
            // An edge for which none is left, on another page, shows the last one again.
            let part = if key.2 { Of::Output } else { Of::Input };
            stood.extend(self.model.stood.get(&key).map(|association| (*association, part)));
        }
        let (from, to) = if on.is_from_data { (data, flow) } else { (flow, data) };
        Ok(Drawable { shows: Shows::Data(stood), edge, from, to })
    }

    /// Whether the flow at `flow` is an association with an end on another flow, by the model or by `edge`, which shows it.
    fn ends_on_a_flow(&self, flow: usize, edge: &RawEdge<'_>) -> bool {
        let is_association = self.model.raw.flows.get(flow).is_some_and(|flow| matches!(flow.sort, Sort::Association(_)));
        let sides = self.model.sides.get(flow).and_then(Option::as_ref);
        let is_on_flow = sides.is_some_and(|sides| sides.from.iter().chain(&sides.to).any(|thing| matches!(thing, Thing::Flow(_))));
        is_association && (is_on_flow || self.joins_an_edge(edge))
    }

    /// Whether the connector of the flow at `flow` has a point of its own that holds glue.
    fn has_point(&self, flow: usize) -> bool {
        self.model.raw.flows.get(flow).is_some_and(|flow| has_own_point(flow.sort))
    }

    /// The end at the flow at `flow`: its own point, and nothing where the page has no such point.
    fn end_on(&self, flow: usize) -> End {
        self.points.get(&flow).map_or(End::Free, |place| End::Flow(*place))
    }

    /// Whether `edge` is drawn from or to another edge, as data that goes along a sequence flow is.
    fn joins_an_edge(&self, edge: &RawEdge<'_>) -> bool {
        [edge.from, edge.to].iter().flatten().any(|end| matches!(end.id.and_then(|id| self.model.raw.drawn.get(id)), Some(Drawn::Edge(..))))
    }

    /// The element of the shape or the edge of a diagram that `end` names.
    fn drawn_thing(&self, end: Ref<'_>) -> Option<Thing> {
        let of = match end.id.and_then(|id| self.model.raw.drawn.get(id)).copied()? {
            Drawn::Shape(at, place) => self.diagrams.get(at)?.shapes.get(place)?.of,
            Drawn::Edge(at, place) => self.diagrams.get(at)?.edges.get(place)?.of,
        };
        thing(self.model.raw.owner(&of?))
    }

    /// How many ends of the flow at `flow` are at no element by the model itself, so that no glue is missed there.
    fn points_of(&self, flow: usize) -> usize {
        let sides = self.model.sides.get(flow).and_then(Option::as_ref);
        sides.map_or(0, |sides| sides.from.iter().take(1).chain(sides.to.first()).filter(|thing| **thing == Thing::Point).count())
    }

    /// The two ends of the flow at `flow`, `None` when one is not on the page or the flow was not made.
    fn ends_of(&mut self, flow: usize, edge: &RawEdge<'a>) -> Option<(End, End)> {
        let sides = self.model.sides.get(flow)?.as_ref()?;
        let end = |thing: &Thing| match thing {
            Thing::Flow(flow) => Some(self.end_on(*flow)),
            Thing::Point => Some(End::Free),
            _ => self.ends.get(thing).copied(),
        };
        let mut sources = sides.from.iter().filter_map(end);
        let (first, more) = (sources.next(), sources.count());
        let to = sides.to.first().and_then(end);
        let from = self.drawn_end(edge.from, edge).or(first);
        let to = self.drawn_end(edge.to, edge).or(to);
        let ends = from.zip(to)?;
        self.model.tell_sources(flow, more.saturating_add(1));
        Some(ends)
    }

    /// The end the edge itself names, which wins over the model's. One that names nothing of the page is counted.
    fn drawn_end(&mut self, end: Option<Ref<'a>>, edge: &RawEdge<'a>) -> Option<End> {
        let end = end?;
        if matches!(end.id.and_then(|id| self.model.raw.drawn.get(id)), Some(Drawn::Edge(..))) {
            let flow = self.drawn_thing(end).and_then(|thing| if let Thing::Flow(flow) = thing { Some(flow) } else { None });
            return Some(flow.map_or(End::Free, |flow| self.end_on(flow)));
        }
        let found = self.drawn_thing(end).and_then(|thing| self.ends.get(&thing)).copied();
        if found.is_none() {
            self.unresolved(edge.id, Some(&end));
        }
        found
    }

    fn link(&mut self, link: Drawable<'_, '_>, scale: &Scale) -> Option<Link> {
        let Drawable { shows, edge, from, to } = link;
        let number = if let Shows::Flow(flow, _) = &shows { Some(*flow) } else { None };
        let ((mut label, kind, condition, categories), envelope, settings) = match shows {
            Shows::Flow(flow, envelope) => {
                let settings = self.model.link_settings(flow, Some(edge), envelope.is_some());
                (self.model.link(flow)?, envelope, settings)
            }
            Shows::Data(associations) => {
                let label = Label { id: data_id(edge).into(), ..Label::default() };
                ((label, LinkKind::Association(Direction::One), None, Arc::default()), None, self.model.data_settings(&associations, edge))
            }
        };
        if matches!(kind, LinkKind::Association(_) | LinkKind::Data) && label.name.is_empty() {
            // BPMN gives an association no name, so DiaCraft writes its text on the edge.
            (label.name, label.text) = (Arc::clone(&edge.name), Arc::clone(&edge.name));
        }
        let path = if edge.points.len() < 2 { Vec::new() } else { edge.points.iter().map(|point| scale.point(*point)).collect() };
        let (look, label_place, text_size) = (edge.look, edge.label.map(|bounds| scale.frame(&bounds)), scale.text_size(edge.text_size));
        Some(Link { label, number, kind, condition, from, to, path, envelope, look, label_place, text_size, categories, settings })
    }
}

/// The connectors `links` in the order of the plane. An end on the own point of a flow names it by its place among them.
fn in_order<'d, 'a>(links: Drawables<'d, 'a>) -> Vec<Drawable<'d, 'a>> {
    let places: HashMap<usize, usize> = links.keys().enumerate().map(|(at, place)| (*place, at)).collect();
    let settled = |end: End| if let End::Flow(place) = end { places.get(&place).map_or(End::Free, |at| End::Flow(*at)) } else { end };
    links.into_values().map(|link| Drawable { from: settled(link.from), to: settled(link.to), ..link }).collect()
}

/// The id of the association that data on a flow becomes: that of its edge, without the end that says it is one.
fn data_id<'a>(edge: &RawEdge<'a>) -> &'a str {
    edge.id.strip_suffix(EDGE_END).unwrap_or(edge.id)
}

/// The place of a lane along its pool's thickness.
fn along(shape: &RawShape<'_>, is_vertical: bool) -> f64 {
    shape.bounds.valid().map_or(f64::INFINITY, |bounds| if is_vertical { bounds.x } else { bounds.y })
}

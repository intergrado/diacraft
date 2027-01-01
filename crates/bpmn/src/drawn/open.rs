//! The page of a file that has no diagram: every process of it, each an area of its own, for DiaCraft to lay out.

use std::collections::{HashMap, HashSet};

use super::placed::thing;
use super::{Shown, has_own_point, is_step};
use crate::error::Error;
use crate::model::{Area, End, Label, Lane, Link, Look, Page, Place, Pool, Step};
use crate::notes::class;
use crate::rank::ranks;
use crate::raw::{Format, Inside, Origin, Owner, RawDiagram, Sort};
use crate::resolve::{Model, Thing};

/// The page being made, and where on it each element is.
struct Build<'m, 'a> {
    model: &'m mut Model<'a>,
    page: Page,
    ends: HashMap<Thing, End>,
    /// The sequence flows inside each process ([`flows_by_process`]).
    flows: HashMap<Option<usize>, Vec<(usize, usize)>>,
}

impl Build<'_, '_> {
    /// Adds a pool with the lanes of `process`, or with one that has no name. → its place in the page's list. It holds the settings of `participant`, when it stands for one, and of the process.
    fn pool(&mut self, (label, many): (Label, bool), participant: Option<usize>, process: Option<usize>, shown: &mut Shown) -> Result<usize, Error> {
        let at = self.page.pools.len();
        let held = process.and_then(|process| self.model.raw.processes.get(process)).map(|process| process.lanes.clone()).unwrap_or_default();
        shown.add_pool(held.len())?;
        let mut lanes = Vec::with_capacity(held.len().max(1));
        for (place, lane) in held.iter().enumerate() {
            let settings = self.model.lane_settings(*lane, None);
            lanes.extend(self.model.lane(*lane, 0.0).map(|lane| Lane { settings, ..lane }));
            self.ends.insert(Thing::Lane(*lane), End::Lane { pool: at, lane: place });
            shown.things.insert(Thing::Lane(*lane));
        }
        if lanes.is_empty() {
            lanes.push(Lane::default());
        }
        let (process_name, is_public) = self.model.process_said(process);
        let settings = self.model.pool_settings(participant, process, None, shown);
        let (number, process) = (process, self.model.process_id(process));
        let (look, place) = (Look::default(), Place::Open);
        self.page.pools.push(Pool {
            label,
            process,
            number,
            many,
            is_vertical: false,
            place,
            strip: None,
            lanes,
            look,
            text_size: None,
            process_name,
            is_public,
            settings,
        });
        Ok(at)
    }

    /// Lays the lanes of the pool at `pool` as the participant at `at` has them.
    fn turn(&mut self, pool: usize, at: usize) {
        if let Some((pool, one)) = self.page.pools.get_mut(pool).zip(self.model.raw.participants.get(at)) {
            pool.is_vertical = one.is_vertical;
        }
    }

    /// Adds the shapes `nodes` of `process`, in `pool` when it has one.
    fn area(&mut self, pool: Option<usize>, process: Option<usize>, nodes: &[usize], shown: &mut Shown) -> Result<(), Error> {
        if pool.is_none() && nodes.is_empty() {
            return Ok(());
        }
        let mut area = Area { pool, ..Area::default() };
        let here: HashSet<usize> = nodes.iter().copied().collect();
        let activity = |model: &Model<'_>, at: usize| model.attached.get(at).copied().flatten().filter(|activity| here.contains(activity));
        // The events on an activity are in front of it, so they come last.
        let (mut first, mut last) = (Vec::new(), Vec::new());
        for at in nodes {
            if activity(self.model, *at).is_some() { last.push(*at) } else { first.push(*at) }
        }
        let lanes = if pool.is_some() { self.lanes_of(process) } else { HashMap::new() };
        let ranks = self.ranks(process, nodes);
        for at in first.iter().chain(&last) {
            let place = self.page.nodes.len();
            let Some(mut node) = self.model.shape(*at, Place::Open) else { continue };
            shown.add_node()?;
            node.settings = self.model.node_settings(*at, None);
            let is_first = shown.things.insert(Thing::Node(*at));
            self.ends.insert(Thing::Node(*at), End::Node(place));
            let host = activity(self.model, *at).and_then(|activity| self.ends.get(&Thing::Node(activity)));
            if is_first && !matches!(host, Some(End::Node(_))) {
                self.model.tell_boundary(*at);
            }
            match host {
                Some(End::Node(activity)) => node.attached = Some(*activity),
                _ if is_step(&node.kind) => {
                    let (lane, rank) = (lanes.get(at).copied().unwrap_or_default(), ranks.get(at).copied().unwrap_or_default());
                    area.steps.push(Step { node: place, lane, rank });
                }
                _ => area.loose.push(place),
            }
            self.page.nodes.push(node);
        }
        self.page.areas.push(area);
        Ok(())
    }

    /// The lane each node of `process` is in, by the nodes its lanes name. The first that names one has it.
    fn lanes_of(&mut self, process: Option<usize>) -> HashMap<usize, usize> {
        let mut found = HashMap::new();
        let lanes = process.and_then(|process| self.model.raw.processes.get(process)).map(|process| process.lanes.clone()).unwrap_or_default();
        for (place, lane) in lanes.iter().enumerate() {
            let Some((id, members)) = self.model.raw.lanes.get(*lane).map(|lane| (lane.id, lane.members.clone())) else { continue };
            for member in &members {
                match self.model.raw.owner(member) {
                    Some(Owner::Node(at)) => {
                        found.entry(at).or_insert(place);
                    }
                    _ => self.model.raw.notes.add(class::REFERENCE_UNRESOLVED, &crate::notes::case(id, member.attribute)),
                }
            }
        }
        found
    }

    /// How far each of `nodes`, those of `process`, is along the sequence flows between them.
    fn ranks(&self, process: Option<usize>, nodes: &[usize]) -> HashMap<usize, usize> {
        let places: HashMap<usize, usize> = nodes.iter().enumerate().map(|(place, at)| (*at, place)).collect();
        let flows = self.flows.get(&process).into_iter().flatten();
        let flows: Vec<(usize, usize)> = flows.filter_map(|(from, to)| places.get(from).copied().zip(places.get(to).copied())).collect();
        nodes.iter().copied().zip(ranks(nodes.len(), &flows)).collect()
    }

    /// Adds the connectors whose two ends are on the page: first those between shapes, then those with an end on another connector.
    fn links(&mut self, shown: &mut Shown) -> Result<(), Error> {
        for on_flows in [false, true] {
            for at in 0..self.model.raw.flows.len() {
                let Some(Some(sides)) = self.model.sides.get(at) else { continue };
                if shown.things.contains(&Thing::Flow(at)) || on_flows != is_on_flow(sides) {
                    continue;
                }
                let end = |thing: &Thing| self.ends.get(thing).copied();
                let mut sources = sides.from.iter().filter_map(end);
                let (from, more) = (sources.next(), sources.count());
                let Some((from, to)) = from.zip(sides.to.first().and_then(end)) else { continue };
                let Some((label, kind, condition, categories)) = self.model.link(at) else { continue };
                shown.add_link()?;
                shown.things.insert(Thing::Flow(at));
                shown.lines.insert(at);
                self.model.tell_sources(at, more.saturating_add(1));
                if [from, to].iter().any(|end| matches!(end, End::Link(_))) {
                    self.model.raw.notes.add(class::END_UNGLUED, &label.id);
                }
                if !on_flows {
                    // Only a connector between shapes has a middle that another can be drawn to.
                    let (link, has_point) = (self.page.links.len(), self.model.raw.flows.get(at).is_some_and(|flow| has_own_point(flow.sort)));
                    self.ends.insert(Thing::Flow(at), if has_point { End::Flow(link) } else { End::Link(link) });
                }
                let settings = self.model.link_settings(at, None, false);
                let (number, path, look) = (Some(at), Vec::new(), Look::default());
                let link = Link {
                    label,
                    number,
                    kind,
                    condition,
                    from,
                    to,
                    path,
                    envelope: None,
                    look,
                    label_place: None,
                    text_size: None,
                    categories,
                    settings,
                };
                self.page.links.push(link);
            }
        }
        Ok(())
    }
}

/// The page of what `diagram` names, or of the whole file.
pub(super) fn page(model: &mut Model<'_>, shown: &mut Shown, diagram: Option<&RawDiagram<'_>>) -> Result<Page, Error> {
    hide_contents(model, shown);
    let named: Option<HashSet<Thing>> =
        diagram.map(|diagram| diagram.shapes.iter().filter_map(|shape| thing(model.raw.owner(shape.of.as_ref()?))).collect());
    let is_here = |thing: Thing| named.as_ref().is_none_or(|named| named.contains(&thing));
    let mut by_process: HashMap<Option<usize>, Vec<usize>> = HashMap::new();
    for (at, node) in model.raw.nodes.iter().enumerate() {
        let is_drawn =
            matches!(node.origin, Origin::Step | Origin::Boundary | Origin::DataObjectReference | Origin::DataStoreReference | Origin::Annotation);
        if is_drawn && !node.is_left_out && node.inside.parent.is_none() && is_here(Thing::Node(at)) {
            by_process.entry(node.inside.process).or_default().push(at);
        }
    }
    let flows = flows_by_process(model, &by_process);
    let in_pools: HashSet<usize> = model.shows.iter().copied().flatten().collect();
    let name = diagram.map(|diagram| diagram.name.to_string()).unwrap_or_default();
    let mut build = Build { model, page: Page { name, ..Page::default() }, ends: HashMap::new(), flows };
    for at in 0..build.model.raw.participants.len() {
        if build.model.raw.participants.get(at).is_none_or(|one| one.is_left_out) || !is_here(Thing::Participant(at)) {
            continue;
        }
        let process = build.model.shows.get(at).copied().flatten();
        let Some(frame) = build.model.participant(at) else { continue };
        let pool = build.pool(frame, Some(at), process, shown)?;
        build.turn(pool, at);
        build.ends.insert(Thing::Participant(at), End::Pool(pool));
        shown.things.insert(Thing::Participant(at));
        let nodes = process.and_then(|process| by_process.remove(&Some(process))).unwrap_or_default();
        build.area(Some(pool), process, &nodes, shown)?;
    }
    for process in 0..build.model.raw.processes.len() {
        let nodes = by_process.remove(&Some(process)).unwrap_or_default();
        // The steps of a process whose pool is on another page stand here with no frame.
        let has_lanes = !in_pools.contains(&process) && build.model.raw.processes.get(process).is_some_and(|process| !process.lanes.is_empty());
        let pool = if has_lanes {
            let Some(label) = build.model.pool_of_process(process, shown) else { continue };
            Some(build.pool((label, false), None, Some(process), shown)?)
        } else {
            None
        };
        build.area(pool, Some(process), &nodes, shown)?;
    }
    // The annotations of a collaboration, which are in no process.
    build.area(None, None, &by_process.remove(&None).unwrap_or_default(), shown)?;
    build.links(shown)?;
    if !build.page.areas.is_empty() {
        let why = match build.model.raw.format {
            Format::Bpmn => "no diagram",
            Format::Xpdl => "no places",
        };
        build.model.raw.notes.add(class::LAYOUT_MADE, why);
    }
    let stands = build.model.stands(None, build.ends.keys().copied(), shown);
    build.page.ids = build.model.page_ids("", stands);
    build.page.process = stands.process;
    build.page.settings = build.model.page_settings(diagram, stands, shown);
    Ok(build.page)
}

/// Counts each sub-process that holds something, drawn closed, and takes what it holds out of what is told to be missing. The front that reads an XPDL file has counted its own.
fn hide_contents(model: &mut Model<'_>, shown: &mut Shown) {
    if model.raw.format == Format::Xpdl {
        return;
    }
    let mut holders = HashSet::new();
    let mut hide = |thing: Thing, inside: Inside| {
        if let Some(parent) = inside.parent {
            holders.insert(parent);
            shown.things.insert(thing);
        }
    };
    model.raw.nodes.iter().enumerate().for_each(|(at, node)| hide(Thing::Node(at), node.inside));
    model.raw.flows.iter().enumerate().for_each(|(at, flow)| hide(Thing::Flow(at), flow.inside));
    let mut holders: Vec<usize> = holders.into_iter().collect();
    holders.sort_unstable();
    for holder in holders {
        if let Some(node) = model.raw.nodes.get(holder).filter(|node| node.inside.parent.is_none()) {
            model.raw.notes.add(class::SUBPROCESS_CONTENT_HIDDEN, node.id);
        }
    }
}

/// The sequence flows between two of the nodes that one process draws, each as the nodes it joins, by the process. They are sorted in one look at the file, however many processes it has.
///
/// A flow from an event on an activity counts as one from the activity, at its place in the file, so that what it leads to comes after the activity.
fn flows_by_process(model: &Model<'_>, drawn: &HashMap<Option<usize>, Vec<usize>>) -> HashMap<Option<usize>, Vec<(usize, usize)>> {
    let homes: HashMap<usize, Option<usize>> = drawn.iter().flat_map(|(process, nodes)| nodes.iter().map(|at| (*at, *process))).collect();
    let mut found: HashMap<Option<usize>, Vec<(usize, usize)>> = HashMap::new();
    for (flow, sides) in model.raw.flows.iter().zip(&model.sides) {
        let Some(sides) = sides.as_ref().filter(|_| matches!(flow.sort, Sort::Sequence(_))) else { continue };
        let (Some(Thing::Node(from)), Some(Thing::Node(to))) = (sides.from.first(), sides.to.first()) else { continue };
        let Some(home) = homes.get(to) else { continue };
        let activity = model.attached.get(*from).copied().flatten().filter(|activity| homes.get(activity) == Some(home));
        let from = activity.unwrap_or(*from);
        if homes.get(&from) == Some(home) {
            found.entry(*home).or_default().push((from, *to));
        }
    }
    found
}

/// Whether a side of a flow is another flow.
fn is_on_flow(sides: &crate::resolve::Sides) -> bool {
    sides.from.iter().chain(&sides.to).any(|thing| matches!(thing, Thing::Flow(_)))
}

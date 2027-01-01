//! The pools and the lanes of a page in the file: participants with a process, black boxes, and the pools of a sub-process, of which the file keeps the
//! lanes alone.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_bpmn::write::model::{Common, Key, Lane, LaneSet, Participant, Process, Scope, Text};
use diacraft_sort::SharedSort as _;

use super::notes::Notes;
use super::page_read::PageRead;
use super::shape_words::{ShapeWords, cut};
use super::stands::{Owner, Stand};
use crate::bpmnfile::user_rows;
use crate::bpmnfile::written::Class;
use crate::draw::container::Holders;
use crate::draw::container::swimlane::POOL_LANE_LABEL;
use crate::draw::{Problem, Reader};
use crate::solutions::process::graph::ElementKind;
use crate::stencil::swimlane::LANE_LABEL;

/// What a pool of a page is in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    /// A participant, a black box when it has no process.
    Participant { has_process: bool },
    /// A lane set of what holds the pool, which is a sub-process.
    LaneSet(Owner),
}

/// A lane that the file has and no pool in the file lists.
struct Loose {
    shape: u32,
    /// Its place in `ProcessGraph::lanes`. A lane that holds nothing is not there.
    at: Option<usize>,
    owner: Owner,
}

/// The pools and lanes of one page.
pub(super) struct Pools<'p, 'd> {
    reader: &'p Reader<'d>,
    read: &'p PageRead<'d>,
    /// Whether the page is what a sub-process holds.
    is_embedded: bool,
    /// What each pool of the graph is, `None` for a hidden one.
    forms: Vec<Option<Form>>,
    loose: Vec<Loose>,
}

impl<'p, 'd> Pools<'p, 'd> {
    pub(super) fn of(reader: &'p Reader<'d>, read: &'p PageRead<'d>, is_embedded: bool) -> Pools<'p, 'd> {
        let mut pools = Pools { reader, read, is_embedded, forms: Vec::new(), loose: Vec::new() };
        let stands = read.stands.pools.iter().enumerate();
        pools.forms = stands.map(|(at, stand)| stand.as_ref().map(|stand| pools.form_of(at, stand))).collect();
        pools.loose = pools.loose_lanes();
        pools
    }

    /// Whether the page is what a sub-process holds.
    pub(super) fn is_embedded(&self) -> bool {
        self.is_embedded
    }

    /// Whether the pool `at` of the graph is a participant of the file, with a process or without.
    pub(super) fn is_participant(&self, at: usize) -> bool {
        matches!(self.forms.get(at), Some(Some(Form::Participant { .. })))
    }

    /// What holds each lane that has a shape in the diagram, by the shape of the lane. A reader draws the lanes of a process and none of a sub-process.
    pub(super) fn lanes_drawn(&self) -> HashMap<u32, Owner> {
        let mut drawn = HashMap::new();
        for (at, _) in self.forms.iter().enumerate().filter(|(_, form)| **form == Some(Form::Participant { has_process: true })) {
            let lanes = self.lanes_of(at);
            if !self.is_plain(&lanes) {
                drawn.extend(lanes.into_iter().map(|(_, shape)| (shape, Owner::Pool(at))));
            }
        }
        let is_in_process = |owner: Owner| matches!(owner, Owner::Pool(_)) || (owner == Owner::Page && !self.is_embedded);
        drawn.extend(self.loose.iter().filter(|lane| is_in_process(lane.owner)).map(|lane| (lane.shape, lane.owner)));
        drawn
    }

    /// The process that a call of this page calls: that of what stands in no pool, or when that is not written the one of the first pool that has one. `holds_beside` is that of
    /// [`has_page_process`](Self::has_page_process).
    pub(super) fn called(&self, holds_beside: bool) -> Option<Key> {
        let page = self.read.on.id;
        if self.has_page_process(holds_beside) {
            return Some(Key::PageProcess(page));
        }
        let first = self.forms.iter().position(|form| *form == Some(Form::Participant { has_process: true }))?;
        self.read.graph.pools.get(first).map(|pool| Key::PoolProcess { page, shape: pool.shape })
    }

    /// Whether the page has a process outside its pools: one without a participant always has, and another when something stands in no pool. `holds_beside` says whether that is so
    /// of its data, its artifacts or its flows.
    pub(super) fn has_page_process(&self, holds_beside: bool) -> bool {
        let has_participant = self.forms.iter().any(|form| matches!(form, Some(Form::Participant { .. })));
        !has_participant || holds_beside || self.loose.iter().any(|lane| lane.owner == Owner::Page) || self.holds_outside()
    }

    /// The participants, in the drawing order of their frames.
    pub(super) fn participants(&self, sheet: usize, notes: &mut Notes) -> Vec<Participant> {
        let page = self.read.on.id;
        let mut participants = Vec::new();
        for (pool, form) in self.read.graph.pools.iter().zip(&self.forms) {
            let Some(Form::Participant { has_process }) = form else { continue };
            let lanes = pool.lanes.iter().filter_map(|lane| self.read.graph.lanes.get(*lane));
            participants.push(Participant {
                common: self.common(pool.shape, sheet, notes),
                process: has_process.then_some(Key::PoolProcess { page, shape: pool.shape }),
                is_many: lanes.filter_map(|lane| self.words(lane.shape)).any(|words| words.is_true("BpmnMultiInstance")),
            });
        }
        participants
    }

    /// The processes of the pools, each with what `content` gives for it, in the drawing order of the frames.
    pub(super) fn processes(&self, mut content: impl FnMut(Owner) -> Scope) -> Vec<Process> {
        let page = self.read.on.id;
        let mut processes = Vec::new();
        for (at, (pool, form)) in self.read.graph.pools.iter().zip(&self.forms).enumerate() {
            if *form != Some(Form::Participant { has_process: true }) {
                continue;
            }
            let row = |row: &str| self.words(pool.shape).map(|words| words.row(row)).unwrap_or_default();
            // The name has the blanks at its ends that the row has, or an opened file would not come back as it was.
            let name =
                self.words(pool.shape).map(|words| words.text("BpmnProcessRef_Name")).filter(|name| !name.trim().is_empty()).unwrap_or_default();
            let common = common(Key::PoolProcess { page, shape: pool.shape }, Text::from(name));
            let is_public = match row("BpmnProcessRef_ProcessType").to_ascii_lowercase().as_str() {
                "private" => Some(false),
                // The word that BPMN 2.0 has for it is `Public`.
                "abstract" => Some(true),
                _ => None,
            };
            processes.push(Process { common, is_public, content: content(Owner::Pool(at)), page_rows: Vec::new() });
        }
        processes
    }

    /// The lane sets of the page, by what holds each: one for the lanes of a pool, and after those one for the lanes that stand in no pool.
    pub(super) fn lane_sets(&self, sheet: usize, notes: &mut Notes) -> HashMap<Owner, Vec<LaneSet>> {
        let members = self.members();
        let mut lane = |shape: u32, at: Option<usize>| {
            let members = at.and_then(|at| members.get(at)).cloned().unwrap_or_default();
            Lane { common: self.common(shape, sheet, notes), members }
        };
        let mut sets: HashMap<Owner, Vec<LaneSet>> = HashMap::new();
        for (at, (pool, form)) in self.read.graph.pools.iter().zip(&self.forms).enumerate() {
            let owner = match form {
                Some(Form::Participant { has_process: true }) => Owner::Pool(at),
                Some(Form::LaneSet(owner)) => *owner,
                Some(Form::Participant { has_process: false }) | None => continue,
            };
            let shown = self.lanes_of(at);
            let is_of_pool = matches!(owner, Owner::Pool(_));
            if is_of_pool && self.is_plain(&shown) {
                continue;
            }
            let name = if is_of_pool { String::new() } else { self.name(pool.shape) };
            let lanes = shown.into_iter().map(|(at, shape)| lane(shape, Some(at))).collect();
            sets.entry(owner).or_default().push(LaneSet { name: Text::from(name), lanes, settings: Arc::default() });
        }
        let mut loose: HashMap<Owner, LaneSet> = HashMap::new();
        for Loose { shape, at, owner } in &self.loose {
            loose.entry(*owner).or_default().lanes.push(lane(*shape, *at));
        }
        for (owner, set) in loose {
            sets.entry(owner).or_default().push(set);
        }
        sets
    }

    /// Notes what the file leaves out of the pools: the phases of each, the frame of one in a sub-process, and the lane of a black box when a person gave it a heading.
    pub(super) fn note(&self, holders: &Holders<'_>, sheet: usize, notes: &mut Notes) -> Result<(), Problem> {
        for (pool, form) in self.read.graph.pools.iter().zip(&self.forms) {
            let (Some(form), Some(words)) = (form, self.words(pool.shape)) else { continue };
            let at = (sheet, self.read.place(pool.shape).unwrap_or(0));
            if has_phases(holders, pool.shape)? {
                notes.add(at, Class::PhasesLeftOut, words.case());
            }
            match form {
                Form::LaneSet(_) => notes.add(at, Class::PoolInSubprocess, words.case()),
                Form::Participant { has_process: false } => {
                    for lane in pool.lanes.iter().filter_map(|lane| self.read.graph.lanes.get(*lane)) {
                        let heading = self.name(lane.shape);
                        if !(heading.is_empty() || [LANE_LABEL, POOL_LANE_LABEL].contains(&heading.as_str())) {
                            notes.add((sheet, self.read.place(lane.shape).unwrap_or(0)), Class::LaneLeftOut, heading);
                        }
                    }
                }
                Form::Participant { has_process: true } => {}
            }
        }
        Ok(())
    }

    fn form_of(&self, at: usize, stand: &Stand) -> Form {
        let holds_one = self.read.stands.fills.get(at) == Some(&true);
        let owner = stand.owner(true);
        if self.is_embedded || owner != Owner::Page {
            return if holds_one { Form::LaneSet(owner) } else { Form::Participant { has_process: false } };
        }
        let pool = self.read.graph.pools.get(at);
        let has_lanes = pool.is_some_and(|pool| pool.lanes.len() > 1);
        let keeps_id =
            || pool.and_then(|pool| self.words(pool.shape)).is_some_and(|words| user_rows::process_id(self.reader, words.sheet()).is_some());
        Form::Participant { has_process: holds_one || has_lanes || keeps_id() }
    }

    /// The lanes of the pool `at` that are not hidden, each by its place in `ProcessGraph::lanes` and its shape.
    fn lanes_of(&self, at: usize) -> Vec<(usize, u32)> {
        let lanes = self.read.graph.pools.get(at).map(|pool| pool.lanes.as_slice()).unwrap_or_default();
        let shown = lanes.iter().filter(|lane| self.read.stands.lanes.get(**lane).is_some_and(Option::is_some));
        shown.filter_map(|at| Some((*at, self.read.graph.lanes.get(*at)?.shape))).collect()
    }

    /// Whether the lanes `lanes` of a pool are none to a reader: one lane without a heading, or no lane.
    fn is_plain(&self, lanes: &[(usize, u32)]) -> bool {
        lanes.len() < 2 && lanes.iter().all(|(_, shape)| self.name(*shape).is_empty())
    }

    /// The lanes that the file has and no pool in it lists, in drawing order.
    fn loose_lanes(&self) -> Vec<Loose> {
        let (graph, stands) = (&self.read.graph, &self.read.stands);
        let owner = |stand: &Stand| {
            let owner = stand.owner(self.is_embedded);
            let has_process = |pool: usize| self.forms.get(pool) == Some(&Some(Form::Participant { has_process: true }));
            // A black box has no process that could hold a lane.
            if matches!(owner, Owner::Pool(pool) if !has_process(pool)) { Owner::Page } else { owner }
        };
        let mut loose = Vec::new();
        for (at, (lane, stand)) in graph.lanes.iter().zip(&stands.lanes).enumerate() {
            if let Some(stand) = stand.as_ref().filter(|_| stands.listed.get(at) != Some(&true)) {
                loose.push(Loose { shape: lane.shape, at: Some(at), owner: owner(stand) });
            }
        }
        let known: HashSet<u32> = graph.lanes.iter().map(|lane| lane.shape).collect();
        for (at, element) in
            graph.elements.iter().enumerate().filter(|(_, element)| element.kind == ElementKind::Lane && !known.contains(&element.shape))
        {
            if let Some(stand) = stands.element(at) {
                loose.push(Loose { shape: element.shape, at: None, owner: owner(stand) });
            }
        }
        loose.shared_sort_by_key(|lane| self.read.place(lane.shape));
        loose
    }

    /// Whether a flow node stands on the page in no pool and no sub-process.
    fn holds_outside(&self) -> bool {
        let elements = self.read.graph.elements.iter().zip(&self.read.stands.elements);
        elements.filter(|(element, _)| element.kind.is_flow_object()).any(|(_, stand)| stand.is_some_and(|stand| stand.owner(false) == Owner::Page))
    }

    /// The flow nodes of each lane of the graph, in drawing order.
    fn members(&self) -> Vec<Vec<Key>> {
        let page = self.read.on.id;
        let mut members = vec![Vec::new(); self.read.graph.lanes.len()];
        for (element, stand) in self.read.graph.elements.iter().zip(&self.read.stands.elements) {
            let lane = stand.and_then(|stand| stand.lane).filter(|_| element.kind.is_flow_object());
            if let Some(members) = lane.and_then(|lane| members.get_mut(lane)) {
                members.push(Key::Shape { page, shape: element.shape });
            }
        }
        members
    }

    fn words(&self, shape: u32) -> Option<ShapeWords<'p, 'd>> {
        self.read.at(shape).map(|at| ShapeWords::new(self.reader, at))
    }

    fn name(&self, shape: u32) -> String {
        self.words(shape).map(|words| words.name()).unwrap_or_default()
    }

    /// The key and the name of the pool or the lane `shape`.
    fn common(&self, shape: u32, sheet: usize, notes: &mut Notes) -> Common {
        let name = self.name(shape);
        let place = self.read.place(shape).unwrap_or(0);
        let name = cut(&name, || notes.add((sheet, place), Class::TextCut, name.clone()));
        common(Key::Shape { page: self.read.on.id, shape }, name)
    }
}

/// What every element of the file has, with nothing but a name.
pub(super) fn common(key: Key, name: Text) -> Common {
    Common { key, name, documentation: Text::default(), categories: Vec::new(), rows: Vec::new(), settings: Arc::default() }
}

/// Whether the frame `frame` has phases: one of its lists holds one.
fn has_phases(holders: &Holders<'_>, frame: u32) -> Result<bool, Problem> {
    for part in holders.parts(frame)? {
        for id in holders.list_members_of(part)? {
            if holders.is_phase(id)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

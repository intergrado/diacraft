//! The ids a drawing keeps of what no shape of it shows, so that a BPMN file written from it has them again.
//!
//! Each is kept once, and only when it can stand in a file. A process that a pool of a page stands for is the pool's, and never the page's.

use std::collections::HashSet;
use std::sync::Arc;

use super::Shown;
use crate::bpsim::Simulation;
use crate::kept::{Answer, Entry};
use crate::model::{Drawing, Page, PageIds, Resource, Settings};
use crate::raw::{Format, Origin, Owner, Raw, RawCollaboration, RawNode, RawResource, Ref};
use crate::resolve::{Model, Thing};
use crate::write::{MOST_CHARS, is_id, is_namespace};

/// What a page stands for beside what it draws, each by its place in the file's list.
#[derive(Clone, Copy, Default)]
pub(super) struct Stands {
    /// Its process outside its pools.
    pub(super) process: Option<usize>,
    pub(super) collaboration: Option<usize>,
}

impl Model<'_> {
    /// What the page of a BPMN file stands for that draws the things `drawn` and whose diagram, when it has one, has a plane that names `plane`.
    pub(super) fn stands(&self, plane: Option<&Ref<'_>>, drawn: impl Iterator<Item = Thing>, shown: &Shown) -> Stands {
        if self.raw.format != Format::Bpmn {
            return Stands::default();
        }
        let named = plane.and_then(|plane| self.raw.owner(plane));
        let (mut process, mut collaboration): (Option<usize>, Option<usize>) = (None, None);
        let in_pools: HashSet<usize> = self.shows.iter().copied().flatten().chain(shown.described.iter().copied()).collect();
        let first = |held: Option<usize>, found: Option<usize>| held.into_iter().chain(found).min();
        // The processes that a pool of this very page stands for.
        let mut here: HashSet<usize> = shown.described.clone();
        for thing in drawn {
            match thing {
                Thing::Node(at) => {
                    let of = self.raw.nodes.get(at).and_then(|node| node.inside.process).filter(|of| !in_pools.contains(of));
                    process = first(process, of);
                }
                Thing::Participant(at) => {
                    here.extend(self.shows.get(at).copied().flatten());
                    collaboration = first(collaboration, self.holder(at, |one| (one.participants.start, one.participants.end)));
                }
                Thing::Flow(at) => collaboration = first(collaboration, self.holder(at, |one| (one.flows.start, one.flows.end))),
                Thing::Lane(_) | Thing::Point => {}
            }
        }
        let process = match named {
            Some(Owner::Process(at)) => Some(at).filter(|at| !here.contains(at)),
            // The page of a sub-process shows what is in it, and no process.
            Some(Owner::Node(_)) => None,
            _ => process,
        };
        let collaboration = match (named, plane.and_then(|plane| plane.id)) {
            (Some(Owner::Collaboration), Some(id)) => self.raw.collaborations.iter().position(|one| one.id == id),
            _ => collaboration,
        };
        Stands { process, collaboration }
    }

    /// The ids of what a page stands for, whose diagram, when it has one, has the id `diagram`.
    pub(super) fn page_ids(&self, diagram: &str, stands: Stands) -> PageIds {
        if self.raw.format != Format::Bpmn {
            return PageIds::default();
        }
        let collaboration = stands.collaboration.and_then(|at| self.raw.collaborations.get(at)).map_or("", |one| one.id);
        // An id of the model is not a diagram's too, whichever of them the file has first.
        let diagram = if self.raw.owners.contains_key(diagram) { "" } else { diagram };
        let collaboration = if self.raw.owners.get(collaboration) == Some(&Owner::Collaboration) { collaboration } else { "" };
        PageIds { diagram: diagram.into(), collaboration: collaboration.into(), process: self.process_id(stands.process) }
    }

    /// The id of the process at `at` of a BPMN file, empty when something before it has the id.
    pub(super) fn process_id(&self, at: Option<usize>) -> Arc<str> {
        let found = at.and_then(|at| Some((at, self.raw.processes.get(at)?.id)));
        let is_its_own = |(at, id): &(usize, &str)| self.raw.format == Format::Bpmn && self.raw.owners.get(*id) == Some(&Owner::Process(*at));
        found.filter(is_its_own).map_or("", |(_, id)| id).into()
    }

    /// The id of the data object or the data store that the reference `node` of a BPMN file stands for.
    pub(super) fn object_id(&self, node: &RawNode<'_>) -> Arc<str> {
        let refers = node.refers.filter(|_| self.raw.format == Format::Bpmn && self.object_of(node).is_some());
        refers.and_then(|refers| refers.id).filter(|id| is_id(id, MOST_CHARS)).unwrap_or_default().into()
    }

    /// The data object or the data store that the reference `node` stands for, by its place in the list of nodes.
    pub(super) fn object_of(&self, node: &RawNode<'_>) -> Option<usize> {
        let wanted = match node.origin {
            Origin::DataObjectReference => Origin::DataObject,
            Origin::DataStoreReference => Origin::DataStore,
            _ => return None,
        };
        match self.raw.owner(node.refers.as_ref()?)? {
            Owner::Node(of) if self.raw.origin(of) == Some(wanted) => Some(of),
            _ => None,
        }
    }

    /// The collaboration whose part of a list, as `part` tells it, the place `at` is in. The parts follow each other in the order of the file.
    fn holder(&self, at: usize, part: impl Fn(&RawCollaboration<'_>) -> (usize, usize)) -> Option<usize> {
        let place = self.raw.collaborations.partition_point(|one| part(one).1 <= at);
        self.raw.collaborations.get(place).filter(|one| part(one).0 <= at).map(|_| place)
    }
}

/// The drawing of `pages`, read from `raw`, whose notes, settings and details go into it, all but its root elements. It has no simulation yet. Of two things with one id the first page's
/// keeps it, and on a page what the page itself stands for before its pools: the order in which a file that DiaCraft writes gives its ids.
pub(super) fn kept(raw: &mut Raw<'_>, mut pages: Vec<Page>) -> Drawing {
    let mut taken: HashSet<Arc<str>> = HashSet::new();
    let mut keep = |id: &mut Arc<str>| {
        if !is_id(id, MOST_CHARS) || !taken.insert(Arc::clone(id)) {
            *id = Arc::default();
        }
    };
    let mut definitions_id: Arc<str> = raw.id.into();
    keep(&mut definitions_id);
    for page in &mut pages {
        [&mut page.ids.process, &mut page.ids.collaboration, &mut page.ids.diagram].into_iter().for_each(&mut keep);
        page.pools.iter_mut().for_each(|pool| keep(&mut pool.process));
    }
    let namespace = if is_namespace(raw.namespace) { raw.namespace } else { "" };
    let model_ids = model_ids(raw);
    let (passed_over, calls_elsewhere) = (raw.passed_over, raw.calls_elsewhere);
    let target_namespace = namespace.into();
    let Raw { resources, settings: places, kept, .. } = raw;
    let mut held = |places: &[usize]| {
        let mut settings = Settings::default();
        kept.give(&mut settings, places, Some);
        let mut entry = Entry::of(settings);
        // The title of the drawing is set after this, so the name of the file is kept beside none.
        kept.give_details(&mut entry, places, Some, |_, detail| if detail.name == "name" { detail.beside(&Arc::default()) } else { Answer::Takes });
        kept.close(entry)
    };
    let settings = held(places);
    let resource = |one: &RawResource| {
        let (id, name) = (Arc::clone(&one.id), Arc::clone(&one.name));
        Resource { id, name, is_entity: one.is_entity, settings: held(&one.settings) }
    };
    let resources = resources.iter().map(resource).collect();
    let notes = std::mem::take(&mut raw.notes);
    let simulation = Simulation::default();
    Drawing {
        pages,
        definitions_id,
        target_namespace,
        resources,
        settings,
        roots: Vec::new(),
        notes,
        passed_over,
        said_again: 0,
        model_ids,
        calls_elsewhere,
        simulation,
    }
}

/// The ids of the processes, collaborations and participants of `raw`, as the file writes them.
fn model_ids(raw: &Raw<'_>) -> Vec<Arc<str>> {
    let processes = raw.processes.iter().map(|one| one.id);
    let collaborations = raw.collaborations.iter().map(|one| one.id);
    let participants = raw.participants.iter().map(|one| one.id);
    processes.chain(collaborations).chain(participants).filter(|id| !id.is_empty()).map(Arc::from).collect()
}

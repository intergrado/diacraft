//! Where the things of a file are in the drawing made of it.

use std::collections::{BTreeMap, HashMap};

use diacraft_bpmn::Named;
use diacraft_bpmn::model::{Kind, Page, Role};
use diacraft_bpsim::{Activity, Asker, Key};

use crate::bpmnfile::roles::Listed;
use crate::bpmnfile::settings::Made;

/// The shapes and the pages of the things of a file, by their numbers in it, each list in the order of the pages.
#[derive(Default)]
pub(super) struct Places {
    nodes: BTreeMap<usize, Vec<Shape>>,
    flows: BTreeMap<usize, Vec<Shape>>,
    /// The frames of the pools of each process.
    frames: BTreeMap<usize, Vec<Shape>>,
    /// The pages that show a process without a pool.
    pages: BTreeMap<usize, Vec<u32>>,
    /// Who works on each activity that is drawn.
    activities: BTreeMap<usize, Vec<Role>>,
}

/// A shape: its page and its `ID` there.
type Shape = (u32, u32);

/// Who asks for an activity, by the number of their role (`None` for the activity itself): what they are, and how their names are spelled.
type Askers = BTreeMap<Option<usize>, (Asker, Vec<String>)>;

impl Places {
    /// Takes what is on `page`, whose shapes `made` has.
    pub(super) fn take_page(&mut self, page: &Page, made: &Made<'_>) {
        let shape = |id: &u32| (made.page, *id);
        for (node, id) in page.nodes.iter().zip(made.nodes) {
            self.nodes.entry(node.number).or_default().push(shape(id));
            if matches!(node.kind, Kind::Activity { .. }) {
                self.activities.entry(node.number).or_insert_with(|| node.roles.clone());
            }
        }
        for (number, id) in page.links.iter().zip(made.links).filter_map(|(link, id)| Some((link.number?, id))) {
            self.flows.entry(number).or_default().push(shape(id));
        }
        for (number, pool) in page.pools.iter().zip(made.pools).filter_map(|(pool, made)| Some((pool.number?, made))) {
            self.frames.entry(number).or_default().push(shape(&pool.frame));
        }
        if let Some(process) = page.process {
            self.pages.entry(process).or_default().push(made.page);
        }
    }

    /// The keys of `named`, none for a thing that is not in the drawing. A process is its pools, and the pages that show it only when it has none.
    pub(super) fn keys(&self, named: Named, listed: &Listed) -> Vec<Key> {
        let shapes = |of: &BTreeMap<usize, Vec<Shape>>, number: usize| -> Vec<Key> {
            of.get(&number).into_iter().flatten().map(|(page, id)| Key::Shape { page: *page, id: *id }).collect()
        };
        match named {
            Named::Node(number) => shapes(&self.nodes, number),
            Named::Flow(number) => shapes(&self.flows, number),
            Named::Process(number) if self.frames.contains_key(&number) => shapes(&self.frames, number),
            Named::Process(number) => self.pages.get(&number).into_iter().flatten().map(|page| Key::Page(*page)).collect(),
            Named::Resource(place) => listed.number(place).map(Key::Resource).into_iter().collect(),
            Named::Role { node, resource, .. } => {
                let Some(resource) = resource.and_then(|place| listed.number(place)) else { return Vec::new() };
                self.nodes.get(&node).into_iter().flatten().map(|(page, id)| Key::Role { page: *page, id: *id, resource }).collect()
            }
        }
    }

    /// The activities that `names` has or has a role of, each with its shapes and with what a selection for it may stand on.
    pub(super) fn activities(&self, names: &HashMap<String, Named>, listed: &Listed) -> Vec<Activity> {
        // The activity itself stands before its roles.
        let mut askers: BTreeMap<usize, Askers> = BTreeMap::new();
        for (name, named) in names {
            let (node, role, asker) = match *named {
                Named::Node(node) => (node, None, Asker::Activity),
                Named::Role { number, node, resource } => (node, Some(number), Asker::Role(resource.and_then(|place| listed.number(place)))),
                Named::Flow(_) | Named::Process(_) | Named::Resource(_) => continue,
            };
            if self.activities.contains_key(&node) {
                let (_, spelled) = askers.entry(node).or_default().entry(role).or_insert_with(|| (asker, Vec::new()));
                spelled.push(name.clone());
            }
        }
        let activity = |(node, askers): (usize, Askers)| Activity {
            shapes: self.nodes.get(&node).cloned().unwrap_or_default(),
            responsible: self.activities.get(&node).map(|roles| listed.responsible(roles)).unwrap_or_default(),
            askers: askers.into_values().collect(),
        };
        askers.into_iter().map(activity).collect()
    }
}

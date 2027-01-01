//! Follows the references of a package once all of it is read, each to the kinds of element it can name, in their order.

use std::collections::HashSet;

use super::front::{Front, Told};
use super::ids::{Home, Named};
use crate::model::{Besides, Form, Kind, Task};
use crate::notes::xpdl_class;
use crate::raw::{Origin, Owner, Ref, Sort};

impl<'a> Front<'a> {
    pub(super) fn follow(&mut self) {
        self.follow_ends();
        self.follow_targets();
        self.follow_tasks();
        self.follow_blocks();
        self.follow_splits();
    }

    /// Finds what each connector joins. An end that finds nothing is told of later: the connector's path may say where it is.
    fn follow_ends(&mut self) {
        for at in 0..self.raw.flows.len() {
            let set = self.given.flows.get(at).and_then(|flow| flow.set);
            let Some(flow) = self.raw.flows.get(at) else { continue };
            let (sort, home) = (flow.sort, Home { process: flow.inside.process, set });
            let find = |end: &Ref<'a>| end.id.and_then(|id| self.end(sort, home, id));
            let (from, to) = (flow.sources.first().and_then(find), flow.target.as_ref().and_then(find));
            let Some(flow) = self.raw.flows.get_mut(at) else { continue };
            flow.sources.iter_mut().for_each(|source| source.found = from);
            flow.target.iter_mut().for_each(|target| target.found = to);
        }
    }

    /// What `id` names as an end of a connector of the sort `sort` that stands in `home`.
    fn end(&self, sort: Sort, home: Home, id: &'a str) -> Option<Owner> {
        let near = |kind| self.ids.near(kind, home, id);
        let step = || near(Named::Step).map(Owner::Node);
        let pool = || near(Named::Pool).map(Owner::Participant);
        let lane = || self.lane(near(Named::Lane)?).map(Owner::Lane);
        let data = || near(Named::Data).map(Owner::Node);
        match sort {
            // One program writes every flow into one process, and so does an example of the standard: a step that no list of its own has is looked for in the whole file.
            Sort::Sequence(_) => self.ids.inside(Named::Step, home, id).or_else(|| self.ids.sole(Named::Step, id)).map(Owner::Node),
            Sort::Message => pool().or_else(step).or_else(lane),
            Sort::Association(_) => {
                let artifact = near(Named::Artifact).map(Owner::Node).or_else(data);
                let flow = || near(Named::Transition).or_else(|| near(Named::MessageFlow)).map(Owner::Flow);
                artifact.or_else(step).or_else(pool).or_else(lane).or_else(flow)
            }
            Sort::Data | Sort::Input { .. } | Sort::Output { .. } => data().or_else(step),
        }
    }

    /// The lane that is drawn for the one at `lane`, as its place in the list of the drawn ones.
    fn lane(&self, lane: usize) -> Option<usize> {
        self.given.lanes.get(*self.leaves.get(lane)?)?.drawn
    }

    /// Finds the activity each boundary event is on.
    fn follow_targets(&mut self) {
        for at in 0..self.raw.nodes.len() {
            let (_, home) = self.home(at);
            let Some(node) = self.raw.nodes.get_mut(at).filter(|node| node.origin == Origin::Boundary) else { continue };
            if let Some(target) = &mut node.refers {
                target.found = target.id.and_then(|id| self.ids.inside(Named::Step, home, id)).map(Owner::Node);
            }
        }
    }

    /// Gives each step that is of the kind of another step that kind. One step is followed: of a step that names a third in its turn no more is known than that it is a task.
    fn follow_tasks(&mut self) {
        let waiting = std::mem::take(&mut self.waiting.tasks);
        let unknown: HashSet<usize> = waiting.iter().map(|(node, _)| *node).collect();
        for (node, named) in waiting {
            let (id, home) = self.home(node);
            let Some(found) = named.id.and_then(|step| self.ids.near(Named::Step, home, step)) else {
                self.unresolved(id, named.attribute);
                continue;
            };
            let found = self.raw.nodes.get(found).filter(|_| !unknown.contains(&found)).and_then(|node| task_of(&node.kind));
            if let Some(Kind::Activity { form: Form::Task { task, .. }, .. }) = self.raw.nodes.get_mut(node).map(|node| &mut node.kind) {
                *task = found.unwrap_or(Task::Plain);
            }
        }
    }

    /// Finds the set each block opens, which says what kind of sub-process it is.
    fn follow_blocks(&mut self) {
        for block in std::mem::take(&mut self.waiting.blocks) {
            let (id, home) = self.home(block.node);
            let set = block.set.id.and_then(|set| self.ids.inside(Named::Set, Home { set: None, ..home }, set));
            if set.is_none() {
                self.unresolved(id, block.set.attribute);
            }
            let kind = set.and_then(|set| self.kinds.get(set)).copied().unwrap_or_default();
            if let Some(node) = self.given.nodes.get_mut(block.node) {
                node.opens = set;
            }
            if let Some(Kind::Activity { form, .. }) = self.raw.nodes.get_mut(block.node).map(|node| &mut node.kind) {
                let besides = match block.is_transaction {
                    true => Besides::Transaction,
                    false if kind.is_event => Besides::Event,
                    false => Besides::Nothing,
                };
                *form = match (kind.ad_hoc, besides) {
                    (Some(in_sequence), besides) => Form::AdHoc { in_sequence, besides },
                    (None, Besides::Transaction) => Form::Transaction,
                    (None, Besides::Event) => Form::EventSubProcess,
                    (None, Besides::Nothing) => Form::SubProcess,
                };
            }
        }
    }

    /// Finds the steps whose split or join the drawing does not show: those that choose between two flows or more, or wait for as many.
    fn follow_splits(&mut self) {
        let mut flows = vec![(0_usize, 0_usize); self.raw.nodes.len()];
        for flow in self.raw.flows.iter().filter(|flow| matches!(flow.sort, Sort::Sequence(_))) {
            let from = flow.sources.first().and_then(|source| source.found);
            let to = flow.target.and_then(|target| target.found);
            let (Some(Owner::Node(from)), Some(Owner::Node(to))) = (from, to) else { continue };
            if let Some((leaving, _)) = flows.get_mut(from) {
                *leaving = leaving.saturating_add(1);
            }
            if let Some((_, entering)) = flows.get_mut(to) {
                *entering = entering.saturating_add(1);
            }
        }
        for split in std::mem::take(&mut self.waiting.splits) {
            let (leaving, entering) = flows.get(split.node).copied().unwrap_or_default();
            if (split.chooses && leaving > 1) || (split.waits && entering > 1) {
                self.waiting.told.push((Told::Node(split.node), xpdl_class::SPLIT_NOT_SHOWN));
            }
        }
    }

    /// The id of the shape at `node` and the list it stands in.
    fn home(&self, node: usize) -> (&'a str, Home) {
        let set = self.given.nodes.get(node).and_then(|node| node.set);
        self.raw.nodes.get(node).map_or(("", Home::default()), |node| (node.id, Home { process: node.inside.process, set }))
    }
}

/// The kind of task a shape is, `None` for one that is no task.
fn task_of(kind: &Kind) -> Option<Task> {
    match kind {
        Kind::Activity { form: Form::Task { task, .. }, .. } => Some(*task),
        _ => None,
    }
}

//! The things of a recipe that have a shape: activities, events, gateways, data, artifacts, messages, pools and lanes, and who does the work.

use std::sync::Arc;

use diacraft_bpmn::write::catches;
use diacraft_bpmn::write::model::{
    Artifact, Called, Data, DataKind, Direction, Gateway, Key, Lane, LaneSet, Node, NodeKind, Page, Participant, Plane, Position, Repeats, Resource,
    Role, RoleKind, Scope, SubProcess, Task, Text, Trigger, Work,
};

use super::{Home, Of, Recipe, Thing, What};

const TASKS: [Task; 9] =
    [Task::Plain, Task::Service, Task::Send, Task::Receive, Task::InstantiatingReceive, Task::User, Task::Manual, Task::Script, Task::BusinessRule];
const SUB_PROCESSES: [SubProcess; 4] =
    [SubProcess::Plain, SubProcess::Transaction, SubProcess::AdHoc { in_sequence: true }, SubProcess::AdHoc { in_sequence: false }];
const REPEATS: [Repeats; 4] = [Repeats::No, Repeats::Standard, Repeats::Parallel, Repeats::Sequential];
const POSITIONS: [Position; 6] = [
    Position::Start,
    Position::StartNonInterrupting,
    Position::Intermediate,
    Position::IntermediateNonInterrupting,
    Position::IntermediateThrowing,
    Position::End,
];
const TRIGGERS: [Trigger; 13] = [
    Trigger::None,
    Trigger::Message,
    Trigger::Timer,
    Trigger::Error,
    Trigger::Escalation,
    Trigger::Cancel,
    Trigger::Compensation,
    Trigger::Conditional,
    Trigger::Link,
    Trigger::Signal,
    Trigger::Terminate,
    Trigger::Multiple,
    Trigger::ParallelMultiple,
];
const GATEWAYS: [Gateway; 7] = [
    Gateway::Exclusive,
    Gateway::Inclusive,
    Gateway::Parallel,
    Gateway::Complex,
    Gateway::EventBased,
    Gateway::ExclusiveEventStart,
    Gateway::ParallelEventStart,
];
const ROLES: [RoleKind; 5] = [RoleKind::Responsible, RoleKind::Accountable, RoleKind::Consulted, RoleKind::Informed, RoleKind::Simulation];
/// The words that references to one data object or data store have in common. An empty one is none.
const SHARED: [Option<&str>; 4] = [None, Some(""), Some("s"), Some("t")];

impl Recipe<'_> {
    /// One of the processes and sub-processes, by its place.
    fn home(&mut self) -> Option<usize> {
        self.bytes.below(self.homes.len())
    }

    /// Whether the page at `page` has processes of its own. The page of a sub-process has none.
    fn has_processes(&self, page: usize) -> bool {
        self.file.pages.get(page).is_some_and(|page| !matches!(page.plane, Plane::Activity(_)))
    }

    pub(super) fn add_activity(&mut self) -> Option<()> {
        let (home, task) = (self.home()?, self.bytes.one_of(&TASKS)?);
        let work = match self.bytes.byte()? % 4 {
            0 | 1 => Work::Task { task, script: self.word()? },
            2 => Work::Call(Called::GlobalTask(task)),
            _ => {
                let called = self.home()?;
                Work::Call(match &self.homes.get(called)?.of {
                    Of::Process(common) => Called::Process(common.key),
                    Of::SubProcess { .. } => Called::Nothing,
                })
            }
        };
        self.add_work(home, work, None).map(drop)
    }

    /// Adds a sub-process that is closed and holds nothing, one with a page of its own, or one that is open on its page.
    pub(super) fn add_sub_process(&mut self) -> Option<()> {
        let (home, sort, is_triggered) = (self.home()?, self.bytes.one_of(&SUB_PROCESSES)?, self.bytes.flag()?);
        let (shows, diagram) = (self.bytes.byte()? % 3, self.diagram()?);
        let page_rows = if self.bytes.flag()? { vec![self.row()?] } else { Vec::new() };
        let number = u32::try_from(self.file.pages.len()).ok()?.checked_add(1)?;
        let work = Work::SubProcess { sort, is_triggered, content: Scope::default(), page_rows };
        let node = self.add_work(home, work, [None, Some(false), Some(true)].get(usize::from(shows)).copied().flatten())?;
        let holder = self.homes.get(home)?;
        let page = match shows {
            0 => return Some(()),
            1 => {
                let plane = Plane::Activity(holder.content.nodes.get(node)?.common.key);
                self.file.pages.push(Page { page: number, plane, collaboration: None, processes: Vec::new(), diagram, settings: Arc::default() });
                self.file.pages.len().checked_sub(1)?
            }
            _ => holder.page,
        };
        self.homes.push(Home { page, of: Of::SubProcess { home, node }, content: Scope::default() });
        Some(())
    }

    /// Adds the activity that does `work`. → its place among the flow nodes of the home.
    fn add_work(&mut self, home: usize, work: Work, is_expanded: Option<bool>) -> Option<usize> {
        let kind = NodeKind::Activity { work, repeats: self.bytes.one_of(&REPEATS)?, is_compensation: self.bytes.flag()? };
        self.add_node(home, kind, is_expanded, |home, node| What::Activity { home, node })
    }

    pub(super) fn add_event(&mut self) -> Option<()> {
        let (home, position) = (self.home()?, self.bytes.one_of(&POSITIONS)?);
        let mut triggers = Vec::new();
        for _ in 0..self.bytes.below(3)? {
            triggers.push(self.bytes.one_of(&TRIGGERS)?);
        }
        let (is_parallel, is_attached) = (self.bytes.flag()?, self.bytes.flag()?);
        let at = if is_attached { self.pick(|thing| matches!(thing.what, What::Activity { home: own, .. } if own == home)) } else { None };
        let attached_to = at.and_then(|at| self.thing(at)).map(|activity| activity.key);
        let has_trigger = triggers.iter().any(|one| !matches!(one, Trigger::None | Trigger::Multiple | Trigger::ParallelMultiple));
        let catches = catches(position, attached_to.is_some(), has_trigger);
        let kind = NodeKind::Event { position, triggers, is_parallel, attached_to };
        self.add_node(home, kind, None, |home, node| What::Event { home, node, catches }).map(drop)
    }

    pub(super) fn add_gateway(&mut self) -> Option<()> {
        let (home, gateway) = (self.home()?, self.bytes.one_of(&GATEWAYS)?);
        let may_have_default = matches!(gateway, Gateway::Exclusive | Gateway::Inclusive | Gateway::Complex);
        self.add_node(home, NodeKind::Gateway(gateway), None, |home, node| What::Gateway { home, node, may_have_default }).map(drop)
    }

    /// Adds the flow node of `kind` to the home at `home`, in one of its lanes when it has any. → its place among the flow nodes there.
    fn add_node(&mut self, home: usize, kind: NodeKind, is_expanded: Option<bool>, what: impl FnOnce(usize, usize) -> What) -> Option<usize> {
        let page = self.homes.get(home)?.page;
        let key = self.key(page)?;
        let (common, lane) = (self.common(key)?, self.bytes.byte()?);
        self.draw(page, key, is_expanded)?;
        let content = &mut self.homes.get_mut(home)?.content;
        let node = content.nodes.len();
        content.nodes.push(Node { common, kind, roles: Vec::new(), default: None, inputs: Vec::new(), outputs: Vec::new() });
        let lanes = content.lanes.first_mut().map(|set| set.lanes.as_mut_slice()).unwrap_or_default();
        if let Some(lane) = usize::from(lane).checked_rem(lanes.len()).and_then(|at| lanes.get_mut(at)) {
            lane.members.push(key);
        }
        self.things.push(Thing { key, page, what: what(home, node) });
        Some(node)
    }

    pub(super) fn add_data(&mut self) -> Option<()> {
        let home = self.home()?;
        let Home { page, of, .. } = self.homes.get(home)?;
        let (page, is_process) = (*page, matches!(of, Of::Process(_)));
        let (says, state, shared) = (self.bytes.byte()?, self.word()?, self.bytes.one_of(&SHARED)?.map(Text::from));
        let is_collection = says & 4 != 0;
        let kind = match says % 4 {
            1 => DataKind::Store { shared },
            // The inputs and the outputs are those of a process.
            2 if is_process => DataKind::Input { is_collection, state },
            3 if is_process => DataKind::Output { is_collection, state },
            _ => DataKind::Object { is_collection, state, shared },
        };
        let key = self.key(page)?;
        let common = self.common(key)?;
        self.draw(page, key, None)?;
        self.homes.get_mut(home)?.content.data.push(Data { common, kind });
        self.things.push(Thing { key, page, what: What::Data });
        Some(())
    }

    /// Adds a group, or a text annotation, which may have a leader to something on its page.
    pub(super) fn add_artifact(&mut self) -> Option<()> {
        let home = self.home()?;
        let page = self.homes.get(home)?.page;
        let key = self.key(page)?;
        let Key::Shape { page: number, shape } = key else { return None };
        let (common, says, text) = (self.common(key)?, self.bytes.byte()?, self.word()?);
        let target = if says % 3 == 0 { self.pick(|thing| thing.page == page) } else { None };
        let mut leader = None;
        if let Some(target) = target.and_then(|at| self.thing(at)) {
            let key = Key::Leader { page: number, shape };
            leader = Some((self.common(key)?, target.key, self.line(key)?));
        }
        self.draw(page, key, None)?;
        self.things.push(Thing { key, page, what: What::Other });
        let artifacts = &mut self.homes.get_mut(home)?.content.artifacts;
        if says % 3 == 1 {
            artifacts.push(Artifact::Group { common, value: text });
            return Some(());
        }
        artifacts.push(Artifact::Annotation { common, text });
        let (common, target, line) = leader?;
        let association = Artifact::Association { common, source: key, target, direction: Direction::None };
        artifacts.push(association);
        self.things.push(Thing { key: line.key, page, what: What::Other });
        self.trace(page, line)
    }

    pub(super) fn add_message(&mut self) -> Option<()> {
        let page = self.bytes.below(self.file.pages.len())?;
        let key = self.key(page)?;
        let common = self.common(key)?;
        self.draw(page, key, None)?;
        self.file.messages.push(common);
        self.things.push(Thing { key, page, what: What::Message });
        Some(())
    }

    /// Adds a pool, with a process of its own and lanes or with neither.
    pub(super) fn add_pool(&mut self) -> Option<()> {
        let page = self.bytes.below(self.file.pages.len())?;
        let key = self.key(page).filter(|_| self.has_processes(page))?;
        let Key::Shape { page: number, shape } = key else { return None };
        let (common, is_many, has_process) = (self.common(key)?, self.bytes.flag()?, self.bytes.flag()?);
        let own = self.common(Key::PoolProcess { page: number, shape })?;
        self.draw(page, key, None)?;
        self.collaboration(page)?.participants.push(Participant { common, process: has_process.then_some(own.key), is_many });
        self.things.push(Thing { key, page, what: What::Pool });
        if has_process {
            self.homes.push(Home { page, of: Of::Process(own), content: Scope::default() });
            for _ in 0..self.bytes.below(4)? {
                self.add_lane(page)?;
            }
        }
        Some(())
    }

    /// Adds a lane to the process that was made last, which the page at `page` shows.
    fn add_lane(&mut self, page: usize) -> Option<()> {
        let (key, name) = (self.key(page)?, self.word()?);
        let common = self.common(key)?;
        self.draw(page, key, None)?;
        let sets = &mut self.homes.last_mut()?.content.lanes;
        if sets.is_empty() {
            sets.push(LaneSet { name, ..LaneSet::default() });
        }
        sets.first_mut()?.lanes.push(Lane { common, members: Vec::new() });
        self.things.push(Thing { key, page, what: What::Other });
        Some(())
    }

    /// Gives an activity a role that it has not, for a resource of the list or for a new one.
    pub(super) fn add_role(&mut self) -> Option<()> {
        let activity = self.pick(|thing| thing.what.is_activity())?;
        let (kind, is_new, is_entity) = (self.bytes.one_of(&ROLES)?, self.bytes.flag()?, self.bytes.flag()?);
        let resource = if is_new || self.file.resources.is_empty() {
            let (name, is_listed) = (self.word()?, self.bytes.flag()?);
            let number = u32::try_from(self.file.resources.len()).ok()?.checked_add(1)?;
            let key = if is_listed { Key::Resource(number) } else { Key::OtherResource(number) };
            self.file.resources.push(Resource { key, name, is_entity, settings: Arc::default() });
            key
        } else {
            let at = self.bytes.below(self.file.resources.len())?;
            self.file.resources.get(at)?.key
        };
        let role = Role { kind, resource };
        let roles = &mut self.node(activity)?.roles;
        if !roles.contains(&role) {
            roles.push(role);
        }
        Some(())
    }

    /// The flow node that the thing at `at` is.
    pub(super) fn node(&mut self, at: usize) -> Option<&mut Node> {
        let (home, node) = self.thing(at)?.what.node()?;
        self.homes.get_mut(home)?.content.nodes.get_mut(node)
    }
}

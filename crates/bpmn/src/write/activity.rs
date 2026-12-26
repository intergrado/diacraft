//! The activities: tasks, sub-processes and calls.

use super::contents::is_port;
use super::model::{Called, Key, Node, NodeKind, Repeats, Role, RoleKind, SubProcess, Task, Work};
use super::part::Part;
use super::says::Says;
use super::writer::Writer;

impl Writer<'_> {
    pub(super) fn activity(&mut self, node: &Node) {
        let NodeKind::Activity { work, repeats, is_compensation } = &node.kind else { return };
        let (common, key) = (&node.common, node.common.key);
        let page_rows = if let Work::SubProcess { page_rows, .. } = work { page_rows.as_slice() } else { &[] };
        let says = Says { page_rows, ..Says::of(common) };
        let attributes = |writer: &mut Self| {
            writer.out.said("name", &common.name);
            writer.work_attributes(key, work);
            if *is_compensation {
                writer.out.attribute("isForCompensation", "true");
            }
            if let Some(default) = node.default {
                writer.refer("default", (default, Part::Itself));
            }
        };
        self.model(element_of(work), (key, Part::Itself), says, attributes, |writer| {
            writer.node_parts(common);
            writer.activity_data(node);
            // Who is responsible comes first.
            let is_first = |role: &&Role| role.kind == RoleKind::Responsible;
            for role in node.roles.iter().filter(is_first).chain(node.roles.iter().filter(|role| !is_first(role))) {
                writer.role(key, role);
            }
            writer.repeats(key, *repeats);
            match work {
                Work::Task { task: Task::Script, script } => writer.own_text((key, Part::Itself), "bpmn:script", script),
                Work::SubProcess { content, .. } => {
                    if content.data.iter().any(is_port) {
                        writer.fault("an input or an output of a process stands in a sub-process");
                    }
                    writer.scope(content, key);
                }
                Work::Task { .. } | Work::Call(_) => {}
            }
        });
    }

    /// Adds the attributes that only some kinds of activity have.
    fn work_attributes(&mut self, key: Key, work: &Work) {
        match work {
            Work::Task { task: Task::InstantiatingReceive, .. } => self.out.attribute("instantiate", "true"),
            Work::SubProcess { sort, is_triggered, .. } => {
                if *is_triggered {
                    self.out.attribute("triggeredByEvent", "true");
                }
                if *sort == (SubProcess::AdHoc { in_sequence: true }) {
                    self.out.attribute("ordering", "Sequential");
                }
            }
            Work::Call(Called::Process(process)) => self.refer("calledElement", (*process, Part::Itself)),
            Work::Call(Called::GlobalTask(_)) => self.refer("calledElement", (self.contents.first_call(key), Part::Called)),
            Work::Task { .. } | Work::Call(Called::Nothing) => {}
        }
    }

    /// Writes that `role` is one of the activity `activity`, in the words of the opened file when they are kept.
    fn role(&mut self, activity: Key, role: &Role) {
        let element = if role.kind == RoleKind::Responsible { "bpmn:performer" } else { "bpmn:resourceRole" };
        let at = (activity, Part::Role(*role));
        if self.kept_role(at, element) {
            return;
        }
        self.model(
            element,
            at,
            Says::default(),
            |writer| writer.out.attribute("name", role.kind.name()),
            |writer| {
                writer.refer_in("bpmn:resourceRef", (role.resource, Part::Itself));
            },
        );
    }

    fn repeats(&mut self, key: Key, repeats: Repeats) {
        let name = match repeats {
            Repeats::No => return,
            Repeats::Standard => "bpmn:standardLoopCharacteristics",
            Repeats::Parallel | Repeats::Sequential => "bpmn:multiInstanceLoopCharacteristics",
        };
        let attributes = |writer: &mut Self| {
            if repeats == Repeats::Sequential {
                writer.out.attribute("isSequential", "true");
            }
        };
        self.model(name, (key, Part::Loop), Says::default(), attributes, |_| {});
    }
}

impl RoleKind {
    /// The name by which the element of a role says in which row it is.
    fn name(self) -> &'static str {
        match self {
            RoleKind::Responsible => "Responsible",
            RoleKind::Accountable => "Accountable",
            RoleKind::Consulted => "Consulted",
            RoleKind::Informed => "Informed",
            RoleKind::Simulation => "Simulation",
        }
    }

    /// The row that a role called `name` goes into. One of any other name is responsible.
    pub fn of_name(name: &str) -> RoleKind {
        let named = [RoleKind::Accountable, RoleKind::Consulted, RoleKind::Informed, RoleKind::Simulation];
        named.into_iter().find(|kind| kind.name() == name.trim()).unwrap_or(RoleKind::Responsible)
    }
}

impl Work {
    /// The local name of the element of an activity that does this work.
    pub fn element_name(&self) -> &'static str {
        element_of(self).trim_start_matches("bpmn:")
    }
}

/// The element of an activity.
fn element_of(work: &Work) -> &'static str {
    match work {
        Work::Task { task, .. } => match task {
            Task::Plain => "bpmn:task",
            Task::Service => "bpmn:serviceTask",
            Task::Send => "bpmn:sendTask",
            Task::Receive | Task::InstantiatingReceive => "bpmn:receiveTask",
            Task::User => "bpmn:userTask",
            Task::Manual => "bpmn:manualTask",
            Task::Script => "bpmn:scriptTask",
            Task::BusinessRule => "bpmn:businessRuleTask",
        },
        Work::SubProcess { sort, .. } => match sort {
            SubProcess::Plain => "bpmn:subProcess",
            SubProcess::Transaction => "bpmn:transaction",
            SubProcess::AdHoc { .. } => "bpmn:adHocSubProcess",
        },
        Work::Call(_) => "bpmn:callActivity",
    }
}

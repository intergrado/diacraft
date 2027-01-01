//! The steps of a process: activities, events and gateways, by the first of the four elements that say which.

use super::front::{Block, Front, Split, Told, reference};
use super::ids::{Home, Named};
use super::part::Part;
use crate::error::Error;
use crate::model::{Form, Kind, Repeats, Task};
use crate::notes::xpdl_class;
use crate::raw::Origin;

/// Whether a step that repeats is a loop or has instances side by side. A `LoopType` of None is not in the schema, and files hold it.
const LOOPS: [(&str, Repeats); 3] = [("None", Repeats::No), ("Standard", Repeats::Standard), ("MultiInstance", Repeats::Parallel)];

const ORDERINGS: [(&str, Repeats); 2] = [("Parallel", Repeats::Parallel), ("Sequential", Repeats::Sequential)];

/// Whether a step is asked to be drawn open.
const VIEWS: [(&str, bool); 2] = [("COLLAPSED", false), ("EXPANDED", true)];

impl<'a> Front<'a> {
    pub(super) fn step(&mut self, part: &Part<'a>, home: Home) -> Result<(), Error> {
        let what = part.parts.iter().find(|part| matches!(part.name(), "Route" | "Implementation" | "BlockActivity" | "Event"));
        let node = match what {
            Some(route) if route.name() == "Route" => self.gateway(part, route, home)?,
            Some(event) if event.name() == "Event" => match self.event(part, event, home)? {
                Some(node) => node,
                None => return Ok(()),
            },
            Some(block) if block.name() == "BlockActivity" => {
                let node = self.activity(part, home, Form::SubProcess)?;
                self.block(part, block, node);
                node
            }
            Some(implementation) => self.implementation(part, implementation, home)?,
            None => self.activity(part, home, plain())?,
        };
        if what.is_none_or(|what| what.name() != "Route") {
            self.split(part, node);
        }
        Ok(())
    }

    /// Adds a step that is an activity: how it repeats, and whether it makes up for another.
    fn activity(&mut self, part: &Part<'a>, home: Home, form: Form) -> Result<usize, Error> {
        let mut repeats = Repeats::No;
        if let Some(how) = part.part("Loop") {
            repeats = self.choose(how, "LoopType", &LOOPS).unwrap_or(Repeats::No);
            if repeats == Repeats::Parallel
                && let Some(instances) = how.part("LoopMultiInstance")
            {
                repeats = self.choose(instances, "MI_Ordering", &ORDERINGS).unwrap_or(repeats);
            }
        }
        let kind = Kind::Activity { form, repeats, is_compensation: part.flag("IsForCompensation", false) };
        self.node(part, home, (Named::Step, Origin::Step), kind)
    }

    /// Adds the step `part` by the first thing its `implementation` holds.
    fn implementation(&mut self, part: &Part<'a>, implementation: &Part<'a>, home: Home) -> Result<usize, Error> {
        let known = ["No", "Task", "Tool", "SubFlow", "GlobalActivityReference", "Reference"];
        let Some(what) = implementation.parts.iter().find(|part| known.contains(&part.name())) else {
            return self.activity(part, home, plain());
        };
        match what.name() {
            "Task" => self.task(part, what, home),
            "Tool" => {
                let node = self.activity(part, home, plain())?;
                self.waiting.told.push((Told::Node(node), xpdl_class::TASK_KIND_UNSUPPORTED));
                Ok(node)
            }
            // What it calls is drawn in its own place, and may be in another file.
            "SubFlow" => {
                let node = self.activity(part, home, Form::CallOfProcess)?;
                self.open(what, node);
                Ok(node)
            }
            "GlobalActivityReference" => {
                let found = what.word("GlobalActivityId").and_then(|id| self.ids.anywhere(Named::GlobalActivity, id));
                let task = found.and_then(|at| self.globals.get(at)).copied();
                let node = self.activity(part, home, Form::CallOfTask(task.unwrap_or(Task::Plain)))?;
                if task.is_none() {
                    self.unresolved(part.word("Id").unwrap_or_default(), "GlobalActivityId");
                }
                Ok(node)
            }
            "Reference" => {
                let node = self.activity(part, home, plain())?;
                self.waiting.tasks.push((node, reference(what, "ActivityId")));
                Ok(node)
            }
            _ => self.activity(part, home, plain()),
        }
    }

    /// Adds the step `part`, which does `task`.
    fn task(&mut self, part: &Part<'a>, task: &Part<'a>, home: Home) -> Result<usize, Error> {
        let script = task.part("TaskScript").and_then(|task| task.part("Script")).map(|script| {
            let mut gathered = crate::text::Gathered::new();
            script.gather(&mut gathered);
            self.finish(gathered, part.word("Id").unwrap_or_default())
        });
        let node = self.activity(part, home, Form::Task { task: kind_of(task), script: script.unwrap_or_default() })?;
        match task.parts.first() {
            Some(other) if other.name() == "TaskReference" => self.waiting.tasks.push((node, reference(other, "TaskRef"))),
            Some(other) if other.name() == "TaskApplication" => self.waiting.told.push((Told::Node(node), xpdl_class::TASK_KIND_UNSUPPORTED)),
            _ => {}
        }
        Ok(node)
    }

    /// Reads which set of steps the block at `node` stands for.
    fn block(&mut self, part: &Part<'a>, block: &Part<'a>, node: usize) {
        // Version 1.0 has another name for it.
        let attribute = if block.word("ActivitySetId").is_none() && block.word("BlockId").is_some() { "BlockId" } else { "ActivitySetId" };
        let is_transaction = part.flag("IsATransaction", false) || part.part("Transaction").is_some();
        self.waiting.blocks.push(Block { node, set: reference(block, attribute), is_transaction });
        self.open(block, node);
    }

    /// Reads whether `what` asks for the step at `node` to be drawn open.
    fn open(&mut self, what: &Part<'a>, node: usize) {
        let asks_open = self.choose(what, "View", &VIEWS).unwrap_or(false);
        if let Some(node) = self.given.nodes.get_mut(node) {
            node.asks_open = asks_open;
        }
    }

    /// Reads how the step `part`, no gateway, splits and joins: what of it a drawing without a gateway does not show depends on the flows it has.
    fn split(&mut self, part: &Part<'a>, node: usize) {
        let is_one_of = |what: &str, words: [&str; 2]| match restriction(part, what) {
            Some(kind) => words.iter().any(|word| word.eq_ignore_ascii_case(kind)),
            None => true,
        };
        let split = Split { node, chooses: !is_one_of("Split", ["AND", "Parallel"]), waits: !is_one_of("Join", ["XOR", "Exclusive"]) };
        if split.chooses || split.waits {
            self.waiting.splits.push(split);
        }
    }

    /// Reads what each global activity does.
    pub(super) fn global_activities(&mut self, package: &Part<'a>) {
        for part in package.listed("GlobalActivities", "GlobalActivity") {
            let task = part.part("Task").or_else(|| part.part("Implementation")?.part("Task"));
            self.own(part, Named::GlobalActivity, Home::default(), self.globals.len());
            self.globals.push(task.map_or(Task::Plain, kind_of));
        }
    }
}

/// The `Type` of the first `what`, a `Split` or a `Join`, in the restrictions of the step `part`.
pub(super) fn restriction<'a>(part: &Part<'a>, what: &str) -> Option<&'a str> {
    let mut restrictions = part.listed("TransitionRestrictions", "TransitionRestriction");
    restrictions.find_map(|restriction| restriction.part(what)?.word("Type"))
}

/// A task of no kind.
fn plain() -> Form {
    Form::Task { task: Task::Plain, script: Default::default() }
}

/// The kind of `task`, by the one element in it.
fn kind_of(task: &Part<'_>) -> Task {
    match task.parts.first() {
        Some(kind) => match kind.name() {
            "TaskService" => Task::Service,
            "TaskSend" => Task::Send,
            "TaskReceive" if kind.flag("Instantiate", false) => Task::InstantiatingReceive,
            "TaskReceive" => Task::Receive,
            "TaskUser" => Task::User,
            "TaskManual" => Task::Manual,
            "TaskScript" => Task::Script,
            "TaskBusinessRule" => Task::BusinessRule,
            _ => Task::Plain,
        },
        None => Task::Plain,
    }
}

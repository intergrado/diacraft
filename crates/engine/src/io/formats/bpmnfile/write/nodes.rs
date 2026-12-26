//! A flow node of the file from an element of the drawing: the element's kind says which it is, and the rows beside it what the graph does not.

use diacraft_bpmn::model::{Position, Repeats, Task, Trigger};
use diacraft_bpmn::write::model::{Called, Key, Node, NodeKind, Scope, SubProcess, Text, Work};

use super::beside::OfNode;
use super::details::PlainCalls;
use super::pools::common;
use super::shape_words::{ShapeWords, cut};
use super::stands::attached_to;
use crate::bpmnfile::user_rows;
use crate::bpmnfile::written::Class;
use crate::draw::Reader;
use crate::draw::subprocess::SubProcessLink;
use crate::solutions::process::graph::{Boundary, Element, ElementKind};

/// What an event says that has several triggers and does not say which: a message and a signal may stand in every place.
const SEVERAL: [Trigger; 2] = [Trigger::Message, Trigger::Signal];

/// What the rest of the drawing gives an element.
#[derive(Default)]
pub(super) struct Given {
    /// What it holds, on a sub-process: what is drawn in it, or its page.
    pub(super) content: Scope,
    /// The process that it calls, on a call activity.
    pub(super) calls: Option<Key>,
    /// The activity in the file that it is attached to, on an event.
    pub(super) attached_to: Option<Key>,
    /// Its default flow and its data.
    pub(super) flows: OfNode,
}

/// Makes one node, and says what of the drawing the file changes in it.
pub(super) struct Making<'m, 'r, 'd> {
    pub(super) reader: &'r Reader<'d>,
    pub(super) words: &'m ShapeWords<'r, 'd>,
    /// Which shapes keep a plain global task that they called in the opened file.
    pub(super) plain: &'m mut PlainCalls<'d>,
    /// Takes each class and its case.
    pub(super) note: &'m mut dyn FnMut(Class, String),
}

impl Making<'_, '_, '_> {
    /// The flow node of `element` with the key `key`; `None` for an element that is none.
    pub(super) fn node(&mut self, element: &Element, key: Key, given: Given) -> Option<Node> {
        let kind = match element.kind {
            ElementKind::Task { task, repeats, for_compensation } => {
                let work = if matches!(element.subprocess, SubProcessLink::Page(_)) {
                    self.change(Class::KindChanged, "Task, saved as a collapsed sub-process");
                    Work::SubProcess { sort: SubProcess::Plain, is_triggered: false, content: given.content, page_rows: Vec::new() }
                } else {
                    Work::Task { task, script: self.script(task) }
                };
                activity(work, repeats, for_compensation)
            }
            ElementKind::SubProcess { boundary: Boundary::Call, repeats, for_compensation, .. } => {
                let called = given.calls.map_or_else(|| self.called(element), Called::Process);
                activity(Work::Call(called), repeats, for_compensation)
            }
            ElementKind::SubProcess { boundary, repeats, for_compensation, is_transaction, is_ad_hoc, .. } => {
                let sort = if is_transaction || boundary == Boundary::Transaction {
                    SubProcess::Transaction
                } else if is_ad_hoc {
                    SubProcess::AdHoc { in_sequence: self.words.row("BpmnAdHocOrdering").eq_ignore_ascii_case("Sequential") }
                } else {
                    SubProcess::Plain
                };
                let work = Work::SubProcess { sort, is_triggered: boundary == Boundary::Event, content: given.content, page_rows: Vec::new() };
                activity(work, repeats, for_compensation)
            }
            ElementKind::Event { position, trigger } => self.event(element, position, trigger, given.attached_to),
            ElementKind::Gateway { gateway, .. } => NodeKind::Gateway(gateway),
            _ => return None,
        };
        let name = self.words.name();
        let name = cut(&name, || (self.note)(Class::TextCut, name.clone()));
        let mut common = common(key, name);
        common.categories = self.words.categories(|| (self.note)(Class::TextCut, self.words.case()));
        let OfNode { default, inputs, outputs } = given.flows;
        Some(Node { common, kind, roles: Vec::new(), default, inputs, outputs })
    }

    /// The text that a script task runs.
    fn script(&mut self, task: Task) -> Text {
        let script = if task == Task::Script { self.words.text("BpmnScript") } else { String::new() };
        if script.trim().is_empty() {
            return Text::default();
        }
        cut(&script, || (self.note)(Class::TextCut, self.words.case()))
    }

    /// What a call activity calls that calls no process of the file: a global task of its own for the types of task that BPMN has one for, and the plain one that the drawing
    /// keeps from the opened file. One that leads to a page calls that or nothing.
    fn called(&mut self, element: &Element) -> Called {
        if !self.words.row("BpmnActivityType").eq_ignore_ascii_case("Task") || matches!(element.subprocess, SubProcessLink::Page(_)) {
            return Called::Nothing;
        }
        match self.words.item::<Task>("BpmnTaskType") {
            task @ (Task::User | Task::Manual | Task::Script | Task::BusinessRule) => Called::GlobalTask(task),
            Task::Plain if self.keeps_plain() => Called::GlobalTask(Task::Plain),
            _ => Called::Nothing,
        }
    }

    /// Whether the shape keeps a plain global task that it called in the opened file.
    fn keeps_plain(&mut self) -> bool {
        let doc = self.reader.doc();
        doc.sheet_of(self.words.sheet()).is_some_and(|sheet| self.plain.has(doc, sheet))
    }

    fn event(&mut self, element: &Element, position: Position, trigger: Trigger, attached: Option<Key>) -> NodeKind {
        match position {
            Position::IntermediateThrowing if attached.is_some() => self.change(Class::KindChanged, "attached event, saved beside its activity"),
            // What it is attached to is hidden, so that it stands in the flow.
            _ if attached.is_none() && attached_to(element).is_some() => {
                self.change(Class::KindChanged, "attached event, saved as an intermediate event");
            }
            Position::IntermediateNonInterrupting if attached.is_none() => {
                self.change(Class::KindChanged, "non-interrupting event, saved as an intermediate event");
            }
            _ => {}
        }
        let is_catching = !matches!(position, Position::IntermediateThrowing | Position::End);
        let is_parallel = trigger == Trigger::ParallelMultiple && is_catching;
        NodeKind::Event { position, triggers: self.triggers(trigger), is_parallel, attached_to: attached }
    }

    /// The definitions of an event whose row says `trigger`: for one of several triggers those that it keeps from an opened file, when it keeps more than one.
    fn triggers(&mut self, trigger: Trigger) -> Vec<Trigger> {
        match trigger {
            Trigger::None => Vec::new(),
            Trigger::Multiple | Trigger::ParallelMultiple => {
                let kept = user_rows::triggers(self.reader, self.words.sheet());
                if kept.len() > 1 {
                    return kept;
                }
                (self.note)(Class::MultipleFilled, self.words.case());
                SEVERAL.to_vec()
            }
            trigger => vec![trigger],
        }
    }

    /// Says that the file has the shape as something else, in the words `what`.
    fn change(&mut self, class: Class, what: &str) {
        let case = self.words.case();
        (self.note)(class, format!("{case}: {what}"));
    }
}

fn activity(work: Work, repeats: Repeats, is_compensation: bool) -> NodeKind {
    NodeKind::Activity { work, repeats, is_compensation }
}

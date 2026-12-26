//! The master each element of a model becomes, and the Shape Data that says its kind.

use std::borrow::Cow;

use diacraft_bpmn::model::{Besides, DataRole, Direction, Form, Gateway, Kind, LinkKind, Node, Position, Task, Trigger};
use diacraft_doc::{Cell, CellAddr, RowKey, Sheet, Value};

use crate::solutions::process::words::{BY_DATA, BY_EVENT, Word};
use crate::stencil::hooks::{TRIGGER_ROWS, TriggerPair};

/// The row of what starts an event or comes of it. The row of each type of event holds the same word.
pub(super) const TRIGGER: &str = TriggerPair::GENERAL;

/// The master of a sub-process, or a call of a process, that is drawn open: the one shape of a page that holds others.
const OPEN: &str = "bpmn.expanded-sub-process";

/// What a Shape Data row is given.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Datum<'a> {
    Text(Cow<'a, str>),
    Truth(bool),
    Count(usize),
}

pub(super) type Rows<'a> = Vec<(&'static str, Datum<'a>)>;

fn word(word: &'static str) -> Datum<'static> {
    Datum::Text(Cow::Borrowed(word))
}

/// Writes `rows` on `sheet`: the value of each, the rest of the row staying the master's.
pub(super) fn write(sheet: &mut Sheet, rows: &Rows<'_>) {
    for (row, datum) in rows {
        let cell = match datum {
            Datum::Text(text) => Cell::constant(Value::from_text(text)).with_unit("STR"),
            Datum::Truth(truth) => Cell::constant(Value::from_text(if *truth { "1" } else { "0" })).with_unit("BOOL"),
            Datum::Count(count) => Cell::constant(Value::from_text(&count.to_string())),
        };
        // A sheet made for this shape takes every row its master has.
        let _ = sheet.set_cell(&CellAddr::in_row("Property", None, RowKey::name(row), "Value"), cell);
    }
}

/// The id of the master `node` becomes.
pub(super) fn master(node: &Node) -> &'static str {
    match &node.kind {
        Kind::Activity { form, .. } => match form {
            Form::Task { .. } => "bpmn.task",
            Form::CallOfTask(_) => "bpmn.call-activity",
            Form::CallOfProcess if !node.is_expanded => "bpmn.call-activity",
            Form::SubProcess | Form::EventSubProcess | Form::Transaction | Form::AdHoc { .. } if !node.is_expanded => "bpmn.sub-process",
            _ => OPEN,
        },
        Kind::Event { position: Position::Start | Position::StartNonInterrupting, .. } => "bpmn.start-event",
        Kind::Event { position: Position::End, .. } => "bpmn.end-event",
        Kind::Event { .. } => "bpmn.intermediate-event",
        Kind::Gateway(_) => "bpmn.gateway",
        Kind::Data { .. } => "bpmn.data-object",
        Kind::Store => "bpmn.data-store",
        Kind::Message => "bpmn.message",
        Kind::Annotation => "bpmn.text-annotation",
        Kind::Group => "bpmn.group",
    }
}

/// Whether `row` is one of the six that hold the word of [`TRIGGER`] once more, one for each type of event.
pub(super) fn is_trigger_again(row: &str) -> bool {
    row != TRIGGER && TRIGGER_ROWS.contains(&row)
}

/// Whether the shape of `node` holds other shapes: a sub-process, or a call of a process, that is drawn open.
pub(super) fn is_open(node: &Node) -> bool {
    master(node) == OPEN
}

/// The row of the categories of an element, when it is in one.
pub(super) fn categories(held: &str) -> Option<(&'static str, Datum<'_>)> {
    (!held.is_empty()).then_some(("BpmnCategories", Datum::Text(Cow::Borrowed(held))))
}

/// The rows that say what kind of thing `node` is, beside its id, its name and its notes, and the categories it is in.
pub(super) fn of_node(node: &Node) -> Rows<'_> {
    let mut rows = of_kind(node);
    rows.extend(categories(&node.categories));
    rows
}

fn of_kind(node: &Node) -> Rows<'_> {
    match &node.kind {
        Kind::Activity { form, repeats, is_compensation } => {
            let mut rows = of_form(form, node.is_expanded);
            rows.push(("BpmnLoopType", word(repeats.word())));
            rows.push(("BpmnIsForCompensation", Datum::Truth(*is_compensation)));
            rows
        }
        Kind::Event { position, trigger } => {
            let mut rows = vec![(TriggerPair::TYPE, word(position.word()))];
            // The general row comes first, and says whether the shape has a mark for the word. The master says of the others that there is none.
            let count = if *trigger == Trigger::None { 1 } else { TRIGGER_ROWS.len() };
            rows.extend(TRIGGER_ROWS.iter().take(count).map(|row| (*row, word(trigger.word()))));
            rows
        }
        Kind::Gateway(gateway) => of_gateway(*gateway, node.has_marker),
        Kind::Data { is_collection, state, role } => {
            let mut rows: Rows<'_> = vec![("BpmnCollection", Datum::Truth(*is_collection)), ("BpmnState", Datum::Text(Cow::Borrowed(state)))];
            match role {
                DataRole::Plain => {}
                DataRole::Input => rows.push(("BpmnDataRole", word("Input"))),
                DataRole::Output => rows.push(("BpmnDataRole", word("Output"))),
            }
            rows
        }
        Kind::Annotation => vec![("BpmnText", Datum::Text(Cow::Borrowed(&node.label.text)))],
        Kind::Group => vec![("BpmnCategoryRef", Datum::Text(Cow::Borrowed(&node.label.text)))],
        Kind::Store | Kind::Message => Vec::new(),
    }
}

fn of_form(form: &Form, is_expanded: bool) -> Rows<'_> {
    match form {
        Form::Task { task, script } => {
            let mut rows: Rows<'_> = vec![("BpmnTaskType", word(task.word()))];
            if *task == Task::InstantiatingReceive {
                rows.push(("BpmnInstantiate", Datum::Truth(true)));
            }
            if !script.is_empty() {
                rows.push(("BpmnScript", Datum::Text(Cow::Borrowed(script))));
            }
            rows
        }
        Form::SubProcess => Vec::new(),
        Form::EventSubProcess => vec![("BpmnBoundaryType", word("Event"))],
        Form::Transaction => vec![("BpmnBoundaryType", word("Transaction")), ("BpmnIsATransaction", Datum::Truth(true))],
        Form::AdHoc { in_sequence, besides } => {
            let mut rows = match besides {
                Besides::Nothing => Vec::new(),
                Besides::Event => of_form(&Form::EventSubProcess, is_expanded),
                Besides::Transaction => of_form(&Form::Transaction, is_expanded),
            };
            rows.extend([("BpmnAdHoc", Datum::Truth(true)), ("BpmnAdHocOrdering", word(if *in_sequence { "Sequential" } else { "Parallel" }))]);
            rows
        }
        Form::CallOfTask(task) => {
            vec![("BpmnActivityType", word("Task")), ("BpmnIsCollapsed", Datum::Truth(false)), ("BpmnTaskType", word(task.word()))]
        }
        Form::CallOfProcess if is_expanded => vec![("BpmnBoundaryType", word("Call"))],
        Form::CallOfProcess => Vec::new(),
    }
}

/// The rows of a gateway. The three that start with no choice between a decision on data and one on events keep the master's rows for it.
fn of_gateway(gateway: Gateway, has_marker: bool) -> Rows<'static> {
    let exclusive = |by: &'static str, marked: bool| {
        vec![("BpmnGatewayType", word(gateway.word())), ("BpmnExclusiveType", word(by)), ("BpmnMarkerVisible", Datum::Truth(marked))]
    };
    match gateway {
        Gateway::Exclusive => exclusive(BY_DATA, has_marker),
        Gateway::EventBased => exclusive(BY_EVENT, false),
        Gateway::Inclusive | Gateway::Parallel | Gateway::Complex | Gateway::ExclusiveEventStart | Gateway::ParallelEventStart => {
            vec![("BpmnGatewayType", word(gateway.word()))]
        }
    }
}

/// The id of the master of a connector.
pub(super) fn link_master(kind: LinkKind) -> &'static str {
    match kind {
        LinkKind::Sequence(_) => "bpmn.sequence-flow",
        LinkKind::Message => "bpmn.message-flow",
        LinkKind::Association(_) => "bpmn.association",
        LinkKind::Data => "bpmn.data-association",
    }
}

/// The rows that say what kind of flow a connector is.
pub(super) fn of_link(kind: LinkKind) -> Rows<'static> {
    match kind {
        LinkKind::Sequence(condition) => vec![("BpmnConditionType", word(condition.word()))],
        LinkKind::Message => Vec::new(),
        LinkKind::Association(direction) => vec![("BpmnDirection", word(direction.word()))],
        LinkKind::Data => vec![("BpmnDirection", word(Direction::One.word()))],
    }
}

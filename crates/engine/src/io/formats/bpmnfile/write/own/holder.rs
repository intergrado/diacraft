//! What of a drawing holds rows in a BPMN file, and which of its rows a reader makes again from the rest of the file, so that they are not written. It is one list for
//! each kind of thing, so that a new row is added in one place.

use diacraft_bpmn::model::{Gateway, Position, Task, Trigger};
use diacraft_bpmn::write::model::{Called, DataKind, NodeKind, SubProcess, Work};

use crate::solutions::process::words::Word;
use crate::stencil::hooks::{TRIGGER_ROWS, TriggerPair};

/// The rows that every element says in the file: its id, its name, its documentation and what kind of element it is.
const OF_EVERY_ELEMENT: [&str; 4] = ["BpmnId", "BpmnName", "BpmnDocumentation", "BpmnElementType"];

/// The rows of a page that the file says. A page has no name of its own in them.
const OF_A_PAGE: [&str; 3] = ["BpmnId", "BpmnDocumentation", "BpmnElementType"];

/// The rows that say who works on an activity, which the roles of the file say.
const OF_AN_ACTIVITY_WHO: [&str; 4] = ["BpmnResponsible", "BpmnAccountable", "BpmnConsulted", "BpmnInformed"];

/// The rows that say what kind of flow a connector is.
const OF_A_CONNECTOR: [&str; 3] = ["BpmnConnectingObjectType", "BpmnConditionType", "BpmnDirection"];

/// The rows that repeat a pool on its lanes, and whether a pool has many instances, which the participant says.
const OF_A_POOL: [&str; 6] = ["BpmnPoolId", "BpmnPoolName", "BpmnPoolDocumentation", "BPMNPoolLanes", "BPMNLanes", "BpmnMultiInstance"];

/// The words of an event's type that an element may leave open.
const LEFT_OPEN: [&str; 3] = ["Intermediate", "Intermediate (Throwing)", "Intermediate (Non-Interrupting)"];

/// What holds the rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holder {
    Activity(Activity),
    /// The position and the trigger that the element of an event says.
    Event {
        position: Position,
        trigger: Trigger,
    },
    Gateway(Gateway),
    Data(Shared),
    Lane,
    Pool,
    /// A sequence flow.
    Flow,
    /// A message flow, an association or a data association.
    Line,
    Annotation,
    Group,
    /// A message, which a message flow shows or which has a shape of its own.
    Message {
        on_a_flow: bool,
    },
    Page,
}

/// What an activity is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Activity {
    Task(Task),
    SubProcess(SubProcess),
    Call(Called),
}

/// Which element a data shape is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shared {
    Object,
    Store,
    /// An input or an output of a process.
    OfProcess {
        is_input: bool,
    },
}

impl Holder {
    /// The holder of a flow node, from what its element says.
    pub(super) fn of_node(kind: &NodeKind) -> Holder {
        match kind {
            NodeKind::Activity { work, .. } => Holder::Activity(match work {
                Work::Task { task, .. } => Activity::Task(*task),
                Work::SubProcess { sort, .. } => Activity::SubProcess(*sort),
                Work::Call(called) => Activity::Call(*called),
            }),
            NodeKind::Event { position, triggers, is_parallel, attached_to } => {
                let definitions: Vec<Trigger> = triggers.iter().copied().filter(|trigger| is_definition(*trigger)).collect();
                said_of_event(*position, &definitions, *is_parallel, attached_to.is_some())
            }
            NodeKind::Gateway(gateway) => Holder::Gateway(*gateway),
        }
    }

    /// The holder of a data element.
    pub(super) fn of_data(kind: &DataKind) -> Holder {
        Holder::Data(match kind {
            DataKind::Object { .. } => Shared::Object,
            DataKind::Store { .. } => Shared::Store,
            DataKind::Input { .. } => Shared::OfProcess { is_input: true },
            DataKind::Output { .. } => Shared::OfProcess { is_input: false },
        })
    }

    /// Whether the file says the value `value` of the row `row` elsewhere, so that a reader makes the row again and it is not written.
    pub(super) fn makes_again(self, row: &str, value: &str) -> bool {
        if self == Holder::Page {
            return OF_A_PAGE.contains(&row);
        }
        if OF_EVERY_ELEMENT.contains(&row) {
            return true;
        }
        if row == "BpmnCategories" {
            // A flow element names its categories by reference.
            return matches!(
                self,
                Holder::Activity(_) | Holder::Event { .. } | Holder::Gateway(_) | Holder::Flow | Holder::Data(Shared::Object | Shared::Store)
            );
        }
        match self {
            Holder::Activity(activity) => OF_AN_ACTIVITY_WHO.contains(&row) || activity_makes_again(activity, row, value),
            Holder::Event { position, trigger } => event_makes_again(position, trigger, row, value),
            Holder::Gateway(gateway) => match row {
                "BpmnGatewayType" => true,
                // A gateway that decides says so by its element, and only the exclusive one shows a mark.
                "BpmnExclusiveType" => matches!(gateway, Gateway::Exclusive | Gateway::EventBased),
                "BpmnMarkerVisible" => gateway == Gateway::Exclusive,
                _ => false,
            },
            Holder::Data(shared) => match row {
                "BpmnCollection" | "BpmnState" => shared != Shared::Store,
                "BpmnDataRole" => matches!(shared, Shared::OfProcess { .. }),
                _ => false,
            },
            Holder::Lane | Holder::Pool => OF_A_POOL.contains(&row),
            Holder::Flow | Holder::Line => OF_A_CONNECTOR.contains(&row),
            Holder::Annotation => row == "BpmnText",
            Holder::Group => row == "BpmnCategoryRef",
            Holder::Message { on_a_flow } => on_a_flow && row == "BpmnInitiating",
            Holder::Page => false,
        }
    }

    /// The word that a reader puts in the row `row` where the element leaves it open. `None` for a row that it does not fill, which has what its master says.
    pub(super) fn fills(self, row: &str) -> Option<&'static str> {
        // A call of nothing is drawn as the call of a task, and the master of a call says that it is one of a sub-process.
        (self == Holder::Activity(Activity::Call(Called::Nothing)) && row == "BpmnActivityType").then_some("Task")
    }
}

/// Whether the element of the activity `activity` says the value of its row.
fn activity_makes_again(activity: Activity, row: &str, value: &str) -> bool {
    match row {
        "BpmnLoopType" | "BpmnIsForCompensation" | "BpmnIsCollapsed" => true,
        // A call of nothing leaves open whether it stands for a task or a sub-process.
        "BpmnActivityType" => activity != Activity::Call(Called::Nothing),
        "BpmnTaskType" => match activity {
            // A plain task has no mark, and two words for that: `None` is what the element says. A word that is no item is none that a reader takes.
            Activity::Task(Task::Plain) | Activity::Call(Called::GlobalTask(Task::Plain)) => value != "Abstract",
            Activity::Task(_) | Activity::Call(Called::GlobalTask(_)) => true,
            Activity::SubProcess(_) | Activity::Call(Called::Nothing | Called::Process(_)) => false,
        },
        "BpmnScript" => activity == Activity::Task(Task::Script),
        "BpmnInstantiate" => matches!(activity, Activity::Task(Task::Receive | Task::InstantiatingReceive)),
        "BpmnBoundaryType" | "BpmnIsATransaction" => !matches!(activity, Activity::Task(_)),
        "BpmnAdHoc" => matches!(activity, Activity::SubProcess(SubProcess::Plain | SubProcess::AdHoc { .. })),
        "BpmnAdHocOrdering" => matches!(activity, Activity::SubProcess(SubProcess::AdHoc { .. })),
        _ => false,
    }
}

/// Whether a trigger is a definition that the element of an event has. An event of several has their definitions and none of its own.
fn is_definition(trigger: Trigger) -> bool {
    !matches!(trigger, Trigger::None | Trigger::Multiple | Trigger::ParallelMultiple)
}

/// What the element of an event says of its position and its trigger.
fn said_of_event(position: Position, definitions: &[Trigger], is_parallel: bool, is_attached: bool) -> Holder {
    let throws = matches!(position, Position::IntermediateThrowing | Position::End);
    let position = match position {
        // A catching event of its own says nothing of whether it interrupts, and a throwing one without a definition nothing of whether it throws.
        Position::IntermediateNonInterrupting if !is_attached => Position::Intermediate,
        Position::IntermediateThrowing if definitions.is_empty() => Position::Intermediate,
        said => said,
    };
    let trigger = match definitions {
        [] => Trigger::None,
        [one] => *one,
        _ if is_parallel && !throws => Trigger::ParallelMultiple,
        _ => Trigger::Multiple,
    };
    Holder::Event { position, trigger }
}

/// Whether the file says the value of a row of an event: its type, its trigger, or the trigger once more in the row of a type of event. A word that no reader takes for the row, for it is no item
/// of its list, is not written either, or a second file would lack it.
fn event_makes_again(position: Position, trigger: Trigger, row: &str, value: &str) -> bool {
    if row == TriggerPair::TYPE {
        value.eq_ignore_ascii_case(position.word()) || !LEFT_OPEN.contains(&value)
    } else if row == TriggerPair::GENERAL {
        // Only a catching event says in BPMN that it waits for all of its triggers.
        let throws = matches!(position, Position::IntermediateThrowing | Position::End);
        !(throws && trigger == Trigger::Multiple && value == Trigger::ParallelMultiple.word())
    } else {
        // A reader fills the rows of all types of event from the trigger, and takes no other word for the row of the event's own type.
        TRIGGER_ROWS.contains(&row) && is_of_the_trigger(position, trigger, value)
            || TriggerPair::of(position.word()).is_some_and(|pair| pair.typed() == row)
    }
}

/// Whether `value` is the word that a reader fills the rows of an event's trigger with: the element's own, or the one that the general row says in its place.
fn is_of_the_trigger(position: Position, trigger: Trigger, value: &str) -> bool {
    let stands_for_all = position == Position::IntermediateThrowing && trigger == Trigger::Multiple && value == Trigger::ParallelMultiple.word();
    stands_for_all || value.eq_ignore_ascii_case(trigger.word())
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/own/holder/tests.rs"]
mod tests;
